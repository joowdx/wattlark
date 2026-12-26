mod summary;

use std::path::{Path, PathBuf};

use laravel::console::{Console, PromptError, command};
use laravel::str::Uuid;

use crate::actions::rebuild::survey::Owner;
use crate::actions::rebuild::{Done, Places, Rebuild};
use crate::config::Wattlark;
use crate::support::{data_file, now_ms};

/// Rebuild the shop's data for this version of the program.
///
/// The shop, its people, machines, items, payment methods and devices stay as they are. Sales,
/// shifts, readings and all else that happened are left out, and stay in a copy that is made first.
#[command("wattlark:rebuild")]
pub async fn rebuild(
    /// The owner who does it; needed only when there is more than one.
    #[arg(long)]
    by: Option<String>,
    /// Go on without asking.
    #[arg(long)]
    yes: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    match carry_out(by.as_deref(), yes, console).await {
        Ok(Some((copy, done))) => {
            for why in done.photos_left {
                console.warn(why);
            }
            console.line(format!("The data from before is in {}.", copy.display()));
            console.line("Start the server.");
            Ok(0)
        }
        Ok(None) => {
            console.line("Nothing was changed.");
            Ok(0)
        }
        Err(why) => {
            console.error(why.to_string());
            console.line("Nothing was changed.");
            Ok(1)
        }
    }
}

/// The folder of the copy and how it went, or `None` when the answer was no.
async fn carry_out(
    by: Option<&str>,
    yes: bool,
    console: &mut Console,
) -> laravel::Result<Option<(PathBuf, Done)>> {
    let rebuild = Rebuild::prepare(places()?).await?;
    let owner = owner(&rebuild.survey.owners, by)?;
    for line in summary::lines(&rebuild.survey, &rebuild.copy, now_ms())? {
        console.line(line);
    }
    if !yes && !agreed(console).await? {
        return Ok(None);
    }
    let done = rebuild.run(owner).await?;
    Ok(Some((rebuild.copy, done)))
}

fn places() -> laravel::Result<Places> {
    let config = laravel::config();
    let wattlark = config.section::<Wattlark>();
    Ok(Places {
        database: data_file::of_the_server()?,
        key: Path::new(&wattlark.key_path).to_owned(),
        identity: wattlark.identity_dir(),
        photos: vec![wattlark.photos_dir(), wattlark.service_photos_dir()],
        data: Path::new(&wattlark.data_dir).to_owned(),
        lock: Path::new(&wattlark.lock_path).to_owned(),
        program: std::env::current_exe()?,
    })
}

/// The one that the new change history names.
fn owner(owners: &[Owner], by: Option<&str>) -> laravel::Result<Uuid> {
    let choices: Vec<_> = owners
        .iter()
        .map(|owner| format!("--by {}", owner.username))
        .collect();
    let choices = choices.join(" or ");
    let why = match (owners, by) {
        ([], _) => "There is no owner in the data.".to_owned(),
        ([only], None) => return Ok(only.id),
        (_, None) => format!("Say which owner does it: {choices}."),
        (_, Some(name)) => match owners.iter().find(|owner| owner.username == name) {
            Some(owner) => return Ok(owner.id),
            None => format!("No owner is called {name}. Use {choices}."),
        },
    };
    Err(laravel::Error::msg(why))
}

async fn agreed(console: &mut Console) -> laravel::Result<bool> {
    if !console.is_interactive() {
        return Err(laravel::Error::msg(
            "There is no terminal to ask on. Add --yes to go on.",
        ));
    }
    let question = console.confirm("Rebuild the shop's data now?");
    match question.default(false).await {
        Err(PromptError::Cancelled) => Ok(false),
        answer => Ok(answer?),
    }
}
