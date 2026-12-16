//! What is remembered about people, and what is not.

use das_keep::People;

#[test]
fn people_are_known_at_their_next_visit_until_they_want_to_be_forgotten() {
    let folder = std::env::temp_dir().join(format!("das_keep-people-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let file = folder.join("some/where.people");
    let account = 0xfeed_beef_dead_cafe_u64;
    {
        let people = People::open(Some(&file)).unwrap();
        assert_eq!(people.of(account), None);
        people.learn(&[(account, [31.5, 2.25]), (7, [20.0, 8.0])]).unwrap();
        // The next version of the server has it open at the same time.
        let next = People::open(Some(&file)).unwrap();
        next.learn(&[(7, [21.0, 7.0])]).unwrap();
        assert_eq!(people.of(7), Some([21.0, 7.0]));
    }
    let people = People::open(Some(&file)).unwrap();
    assert_eq!(people.of(account), Some([31.5, 2.25]));
    people.forget(account).unwrap();
    assert_eq!((people.of(account), people.of(7)), (None, Some([21.0, 7.0])));
    // Not even in what the disk still holds.
    let number = account.to_be_bytes();
    for entry in std::fs::read_dir(folder.join("some")).unwrap() {
        let bytes = std::fs::read(entry.unwrap().path()).unwrap();
        assert!(!bytes.windows(8).any(|window| window == number), "it is still in a file");
    }
    let other = folder.join("notes.txt");
    std::fs::write(&other, "these are my notes, and not a database at all").unwrap();
    let why = People::open(Some(&other)).err().unwrap();
    assert!(why.contains("notes.txt") && why.contains("cannot remember people"), "{why}");
    std::fs::remove_dir_all(&folder).unwrap();
}
