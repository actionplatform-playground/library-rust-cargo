use library_rust_cargo::hello;

#[test]
fn greets_from_outside_the_crate() {
    assert_eq!(hello("ana"), "hello, ana");
}
