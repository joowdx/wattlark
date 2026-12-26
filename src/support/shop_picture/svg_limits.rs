//! A few bytes of SVG can ask for hours of drawing or for more memory than the server has. What a
//! drawing asks for is estimated here before it is done, far above what any logo needs.

use std::collections::HashMap;
use std::mem::replace;

use resvg::tiny_skia::{Rect, Transform};
use resvg::usvg::filter::{Filter, Kind};
use resvg::usvg::roxmltree::{Document, Node, NodeId};
use resvg::usvg::{self, ClipPath, Fill, Group, ImageKind, Mask, Paint, Path, Pattern, Stroke};

use crate::support::pictures::PictureRefusal::{self, Unreadable};

/// Bytes of XML once every entity, or every copy, is written out.
const MAX_WRITTEN_OUT: usize = 64 * 1024 * 1024;
/// Close to nanoseconds.
const MAX_WORK: f64 = 1e9;
/// A layer reaches this many times over the canvas at most, by what `resvg` does.
const WIDEST_LAYER: f64 = 25.0;

/// Drawing programs name addresses by entities, one after another and none within another.
pub(super) fn check_entities(text: &str) -> Result<(), PictureRefusal> {
    const DECLARED: &str = "<!ENTITY";
    let mut rest = text.find(DECLARED).map_or("", |start| &text[start..]);
    let mut longest = 0;
    while let Some(declaration) = rest.strip_prefix(DECLARED) {
        let mut parts = declaration.splitn(3, '"');
        let (Some(name), Some(value), Some(after)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err(Unreadable);
        };
        if name.contains(['\'', '<', '>']) || value.contains(['&', '<']) {
            return Err(Unreadable);
        }
        longest = longest.max(value.len());
        let after = after.trim_start().strip_prefix('>').ok_or(Unreadable)?;
        rest = after.trim_start();
    }
    let written_out = text.matches('&').count() * longest;
    if rest.contains(DECLARED) || written_out > MAX_WRITTEN_OUT {
        return Err(Unreadable);
    }
    Ok(())
}

/// Whatever an element refers to is copied for it, and a marker for each point of a line.
pub(super) fn check_copies(document: &Document) -> Result<(), PictureRefusal> {
    let elements = || document.descendants().filter(Node::is_element);
    let mut copies = Copies {
        by_id: elements()
            .filter_map(|element| Some((element.attribute("id")?, element)))
            .collect(),
        ..Copies::default()
    };
    let (mut markers, mut styled) = (0, 0);
    for element in elements() {
        match element.tag_name().name() {
            "marker" => markers += copies.of(element, 0).ok_or(Unreadable)?,
            "style" => styled += copies.styled(element).ok_or(Unreadable)?,
            _ => {}
        }
    }
    copies = Copies {
        by_id: copies.by_id,
        known: HashMap::new(),
        markers,
        styled,
    };
    copies.of(document.root_element(), 0).ok_or(Unreadable)?;
    Ok(())
}

#[derive(Default)]
struct Copies<'a, 'input> {
    by_id: HashMap<&'a str, Node<'a, 'input>>,
    known: HashMap<NodeId, usize>,
    /// The size of all markers, and of all that style sheets refer to: any element may use them.
    markers: usize,
    styled: usize,
}

impl<'a, 'input> Copies<'a, 'input> {
    /// The size of an element with all it refers to; `None` when that is too much.
    fn of(&mut self, element: Node<'a, 'input>, depth: usize) -> Option<usize> {
        const ELEMENT: usize = 200;
        const MAX_DEPTH: usize = 200;
        if let Some(size) = self.known.get(&element.id()) {
            return Some(*size);
        }
        if depth > MAX_DEPTH {
            return None;
        }
        // One that refers to itself is not drawn.
        self.known.insert(element.id(), 0);
        let mut size = ELEMENT + self.styled;
        for child in element.children().filter(Node::is_element) {
            size += self.of(child, depth + 1)?;
        }
        for attribute in element.attributes() {
            size += attribute.value().len();
            if matches!(attribute.name(), "d" | "points") {
                size += (attribute.value().len() / 2).checked_mul(self.markers)?;
            }
            for target in self.targets(attribute.value()) {
                size += self.of(target, depth + 1)?;
            }
        }
        if size > MAX_WRITTEN_OUT {
            return None;
        }
        self.known.insert(element.id(), size);
        Some(size)
    }

    fn styled(&mut self, sheet: Node<'a, 'input>) -> Option<usize> {
        let mut size = 0;
        for text in sheet.children().filter_map(|part| part.text()) {
            for target in self.targets(text) {
                // Colours are shared and not copied.
                if !target.tag_name().name().ends_with("Gradient") {
                    size += self.of(target, 0)?;
                }
            }
        }
        Some(size)
    }

    fn targets(&self, text: &str) -> Vec<Node<'a, 'input>> {
        let ends = [')', '"', '\'', ' ', ';'];
        text.split('#')
            .skip(1)
            .filter_map(|named| self.by_id.get(named.split(ends).next()?).copied())
            .collect()
    }
}

pub(super) fn check_work(
    tree: &usvg::Tree,
    transform: Transform,
    width: u32,
    height: u32,
) -> Result<(), PictureRefusal> {
    let canvas = f64::from(width) * f64::from(height);
    let mut work = Work {
        left: MAX_WORK,
        widest: canvas * WIDEST_LAYER,
    };
    work.nodes(tree.root(), transform, canvas).ok_or(Unreadable)
}

/// Goes over a drawing as `resvg` does, and stops as soon as it is too much. What takes memory
/// counts at least ten for each pixel, which keeps that under 400 MB.
struct Work {
    left: f64,
    widest: f64,
}

impl Work {
    fn spend(&mut self, work: f64) -> Option<()> {
        self.left -= work;
        (self.left >= 0.0).then_some(())
    }

    fn nodes(&mut self, group: &Group, transform: Transform, canvas: f64) -> Option<()> {
        for node in group.children() {
            self.spend(1000.0)?;
            match node {
                usvg::Node::Group(group) => self.group(group, transform, canvas)?,
                usvg::Node::Path(path) => self.path(path, transform, canvas)?,
                usvg::Node::Image(image) => {
                    self.spend(canvas * 10.0)?;
                    if let ImageKind::SVG(tree) = image.kind() {
                        let widest = replace(&mut self.widest, canvas * WIDEST_LAYER);
                        self.nodes(tree.root(), transform, canvas)?;
                        self.widest = widest;
                    }
                }
                usvg::Node::Text(_) => {}
            }
        }
        Some(())
    }

    fn group(&mut self, group: &Group, transform: Transform, canvas: f64) -> Option<()> {
        let transform = transform.pre_concat(group.transform());
        if !group.should_isolate() {
            return self.nodes(group, transform, canvas);
        }
        let layer = area(group.layer_bounding_box().to_rect(), transform).min(self.widest);
        self.spend(layer * 10.0)?;
        self.nodes(group, transform, layer)?;
        for filter in group.filters() {
            self.filter(filter, transform, layer)?;
        }
        if let Some(clip) = group.clip_path() {
            self.clip(clip, transform, layer)?;
        }
        group
            .mask()
            .map_or(Some(()), |mask| self.mask(mask, transform, layer))
    }

    fn clip(&mut self, clip: &ClipPath, transform: Transform, layer: f64) -> Option<()> {
        self.spend(layer * 10.0)?;
        self.nodes(clip.root(), transform.pre_concat(clip.transform()), layer)?;
        clip.clip_path()
            .map_or(Some(()), |clip| self.clip(clip, transform, layer))
    }

    fn mask(&mut self, mask: &Mask, transform: Transform, layer: f64) -> Option<()> {
        self.spend(layer * 10.0)?;
        self.nodes(mask.root(), transform, layer)?;
        mask.mask()
            .map_or(Some(()), |mask| self.mask(mask, transform, layer))
    }

    fn path(&mut self, path: &Path, transform: Transform, canvas: f64) -> Option<()> {
        let points = path.data().points();
        let seen = area(path.stroke_bounding_box(), transform).min(canvas);
        let paints = [
            path.fill().map(Fill::paint),
            path.stroke().map(Stroke::paint),
        ];
        for paint in paints.into_iter().flatten() {
            self.spend(seen + 50.0 * points.len() as f64)?;
            if let Paint::Pattern(pattern) = paint {
                self.pattern(pattern, transform)?;
            }
        }
        if let Some(dashes) = path.stroke().and_then(Stroke::dasharray) {
            let length: f32 = points
                .windows(2)
                .map(|ends| ends[0].distance(ends[1]))
                .sum();
            let count = f64::from(length) / f64::from(dashes.iter().sum::<f32>());
            self.spend(500.0 * count.min(1e6))?;
        }
        Some(())
    }

    fn pattern(&mut self, pattern: &Pattern, transform: Transform) -> Option<()> {
        let (across, down) = transform.pre_concat(pattern.transform()).get_scale();
        let scale = Transform::from_scale(across, down);
        let tile = area(pattern.rect().to_rect(), scale);
        self.spend(tile * 20.0)?;
        self.nodes(pattern.root(), scale, tile)
    }

    fn filter(&mut self, filter: &Filter, transform: Transform, layer: f64) -> Option<()> {
        let region = area(filter.rect().to_rect(), transform).min(layer);
        let (across, down) = transform.get_scale();
        for step in filter.primitives() {
            let each = match step.kind() {
                Kind::Turbulence(clouds) => 100.0 * f64::from(clouds.num_octaves()),
                Kind::Morphology(brush) => {
                    let wide = f64::from(brush.radius_x().get() * across).ceil() * 2.0;
                    let high = f64::from(brush.radius_y().get() * down).ceil() * 2.0;
                    (2.0 * wide * high).min(2.0 * region)
                }
                Kind::ConvolveMatrix(grid) => 5.0 * grid.matrix().data().len() as f64,
                Kind::Merge(merge) => 10.0 * merge.inputs().len() as f64,
                Kind::Image(image) => {
                    self.nodes(image.root(), transform, region)?;
                    0.0
                }
                _ => 30.0,
            };
            self.spend(region * (20.0 + each))?;
        }
        Some(())
    }
}

/// What cannot be measured counts as without end.
fn area(rect: Rect, transform: Transform) -> f64 {
    rect.transform(transform).map_or(f64::INFINITY, |rect| {
        f64::from(rect.width()) * f64::from(rect.height())
    })
}
