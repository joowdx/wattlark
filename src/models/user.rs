use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Attendant,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: Uuid,
    #[auth(username)]
    pub username: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub role: Role,
    #[default]
    pub enabled: bool,
    /// The shop an attendant works in; None for the owner (003 research R1).
    pub shop_id: Option<Uuid>,
    pub created_ms: i64,
}

impl User {
    /// The usernames of `ids`, for the rows that name who did something.
    pub async fn names(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<std::collections::HashMap<Uuid, String>> {
        let users = Self::query().filter(Self::id.is_in(ids)).get().await?;
        Ok(users.into_iter().map(|u| (u.id, u.username)).collect())
    }

    /// Who can do something in `shop`: its attendants and the owners, by username.
    pub async fn working_in(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let mut people = Self::query().order_by(Self::username).get().await?;
        people.retain(|u| u.is_owner() || u.shop_id == Some(shop));
        Ok(people)
    }

    /// The owners' ids, to tell their sales from the attendants'.
    pub async fn owner_ids() -> laravel::Result<std::collections::HashSet<Uuid>> {
        let owners = Self::query()
            .filter(Self::role.eq(Role::Owner))
            .get()
            .await?;
        Ok(owners.into_iter().map(|u| u.id).collect())
    }

    pub fn is_owner(&self) -> bool {
        self.role == Role::Owner
    }

    pub fn is_attendant(&self) -> bool {
        self.role == Role::Attendant
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().user_name(),
            password: "password",
            role: Role::Owner,
            created_ms: crate::support::now_ms(),
        })
    }

    /// An enabled attendant of `shop`.
    pub fn attendant(self, shop: Uuid) -> Self {
        self.state(move |user, _| user.role(Role::Attendant).shop_id(Some(shop)))
    }
}
