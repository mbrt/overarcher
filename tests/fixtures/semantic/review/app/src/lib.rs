pub fn one() -> u8 {
    1
}
pub fn two() -> u8 {
    2
}
pub const fn constant_one() -> u8 { 1 }
pub const fn constant_two() -> u8 { 2 }
// Keep both declarations on one physical line: their display locations coincide.
const _: u8 = constant_one(); const _: u8 = constant_two();
pub trait First {
    fn ping(&self) -> u8;
}
pub trait Second {
    fn ping(&self) -> u8;
}
#[derive(semantic_review_macros::First, semantic_review_macros::Second)]
pub struct Subject;
pub fn first(subject: &Subject) -> u8 {
    <Subject as First>::ping(subject)
}
pub fn second(subject: &Subject) -> u8 {
    <Subject as Second>::ping(subject)
}
pub fn nested_a() {
    fn inner() {
        one();
    }
    inner();
}
pub fn nested_b() {
    fn inner() {
        two();
    }
    inner();
}

pub struct Marker;
pub trait Associated {
    type Item;
}
impl Associated for Marker {
    type Item = u8;
}
pub fn identity<T>(value: T) -> T {
    value
}
pub fn qualified_types() -> <Marker as Associated>::Item {
    let value: <Marker as Associated>::Item = identity::<u8>(one());
    value
}
pub struct Generic<T>(pub T);
impl<T> Generic<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}
pub fn turbofish_types() -> Generic<Marker> {
    Generic::<Marker>::new(Marker)
}

pub struct Iter;
pub struct Cursor;
impl IntoIterator for Iter {
    type Item = u8;
    type IntoIter = Cursor;
    fn into_iter(self) -> Self::IntoIter {
        Cursor
    }
}
impl Iterator for Cursor {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}
pub fn implicit_for() -> u8 {
    let mut total = 0;
    for value in Iter {
        total += value;
    }
    total
}
pub fn generic_for<T: IntoIterator<Item = u8>>(values: T) -> u8 {
    let mut total = 0;
    for value in values {
        total += value;
    }
    total
}

pub struct ReadyValue;
pub struct FutureValue;
impl std::future::IntoFuture for ReadyValue {
    type Output = u8;
    type IntoFuture = FutureValue;
    fn into_future(self) -> Self::IntoFuture {
        FutureValue
    }
}
impl std::future::Future for FutureValue {
    type Output = u8;
    fn poll(self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>) -> std::task::Poll<u8> {
        std::task::Poll::Ready(one())
    }
}
pub async fn awaiting() -> u8 {
    ReadyValue.await
}
pub fn fallible() -> Result<u8, std::convert::Infallible> {
    Ok(one())
}
pub fn residual() -> Result<u8, std::convert::Infallible> {
    let value = fallible()?;
    Ok(value)
}

pub struct Triple(pub u8, pub u8, pub u8);
pub enum Envelope {
    Payload(u8, u8, u8, u8),
    Empty,
}
pub fn destructure(value: Triple) -> u8 {
    let Triple(first, _, last) = value;
    first + last
}
pub fn destructure_rest(value: Envelope) -> u8 {
    match value {
        Envelope::Payload(first, .., last) => first + last,
        Envelope::Empty => 0,
    }
}
pub struct Wrapper(pub Triple);
impl std::ops::Deref for Wrapper {
    type Target = Triple;
    fn deref(&self) -> &Triple {
        &self.0
    }
}
impl std::ops::DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Triple {
        &mut self.0
    }
}
pub fn implicit_deref(value: Wrapper) -> u8 {
    value.2
}
pub fn implicit_deref_mut(mut value: Wrapper) {
    value.2 = one();
}

pub struct Show;
impl std::fmt::Display for Show {
    fn fmt(&self, display_formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        display_formatter.write_str("display")
    }
}
impl std::fmt::Debug for Show {
    fn fmt(&self, debug_formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        debug_formatter.write_str("debug")
    }
}
pub struct Named;
impl std::fmt::Debug for Named {
    fn fmt(&self, named_formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        named_formatter.write_str("named")
    }
}
pub fn formatting(s: Show, width: usize, precision: usize) -> String {
    format!("{s:width$.precision$} {s:?}")
}
#[allow(unused_variables)]
pub fn formatting_named(s: Show) -> String {
    format!("{s:?}", s = Named)
}
#[allow(unused_variables)]
pub fn formatting_named_raw(r#type: Show) -> String {
    format!("{type:?}", r#type = Named)
}
pub fn formatting_positional(s: Show, width: usize, precision: usize) -> String {
    format!("{1:0$.2$}", width, s, precision)
}
pub fn formatting_star(s: Show, precision: usize) -> String {
    format!("{:.*}", precision, s)
}
pub fn formatting_generic<T: std::fmt::Display>(s: T) -> String {
    format!("{s}")
}
pub fn formatting_concat(s: Show) -> String {
    format!(concat!("left ", "{}"), s)
}
pub fn formatting_multiline(s: Show) -> String {
    format!(
        r#"first line
capture:{s}
last line"#
    )
}
pub fn formatting_escaped(s: Show) -> String {
    format!("\u{7b}s\u{7d}")
}
pub fn formatting_styles(value: u8, pointer: &u8) -> String {
    format!(
        "{value:b} {value:o} {value:x} {value:X} {value:e} {value:E} {value:?} {value} {pointer:p}"
    )
}
