use sqlx_batch::BatchInserter;

#[derive(BatchInserter)]
struct SomeStruct {
    elem_1: i32,
    elem_2: Option<String>,
    elem_3: Option<bool>,
}

#[test]
fn test_batch_insert() {
    let mut inserter = SomeStructInserter::new();

    for elem in [
        SomeStruct {
            elem_1: 123,
            elem_2: None,
            elem_3: Some(true),
        },
        SomeStruct {
            elem_1: 345,
            elem_2: Some(String::from("Hello")),
            elem_3: None,
        },
    ] {
        inserter.add(elem);
    }

    assert_eq!(
        inserter,
        SomeStructInserter {
            elem_1: vec![123, 345],
            elem_2: vec![None, Some(String::from("Hello"))],
            elem_3: vec![Some(true), None]
        }
    )
}

#[test]
fn test_from_vec() {
    let elems = vec![
        SomeStruct {
            elem_1: 123,
            elem_2: None,
            elem_3: Some(true),
        },
        SomeStruct {
            elem_1: 345,
            elem_2: Some(String::from("Hello")),
            elem_3: None,
        },
    ];

    assert_eq!(
        SomeStructInserter::from(elems),
        SomeStructInserter {
            elem_1: vec![123, 345],
            elem_2: vec![None, Some(String::from("Hello"))],
            elem_3: vec![Some(true), None]
        }
    );
}
