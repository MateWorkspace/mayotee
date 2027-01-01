use backend::domain::usecases::PageSlice;

#[test]
fn page_slices_track_items_and_total() {
    let slice = PageSlice::new(vec![1, 2], 10);
    assert_eq!(slice.items, vec![1, 2]);
    assert_eq!(slice.total, 10);
    let all = PageSlice::of(vec!["a", "b", "c"]);
    assert_eq!(all.total, 3);
}
