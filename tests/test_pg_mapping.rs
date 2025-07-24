use sqlx::Execute;
use sqlx_batch::BatchInserter;

#[derive(BatchInserter)]
#[pgtable = "test_table"]
struct SomeStruct {
    elem_1: i32,
    elem_2: Option<String>,
    #[colname = "renamed_elem_3"]
    elem_3: Option<bool>,
}

#[derive(BatchInserter)]
#[pgtable = "keyed_test_table"]
struct SomeKeyedStruct {
    elem_1: i32,
    elem_2: Option<String>,
    #[key]
    #[colname = "renamed_elem_3"]
    elem_3: bool,
}

#[derive(BatchInserter)]
#[pgtable = "all_keyed_test_table"]
struct SomeAllKeyedStruct {
    #[key]
    elem_1: i32,
    #[key]
    elem_2: Option<String>,
    #[key]
    #[colname = "renamed_elem_3"]
    elem_3: bool,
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

    let query = SomeStructInserter::from(elems).build();
    assert_eq!(
        &query.sql(),
        &r#"INSERT INTO "test_table" (elem_1,elem_2,"renamed_elem_3") SELECT * FROM UNNEST ($1::integer[],$2::text[],$3::bool[])"#
    );
}

#[test]
fn test_from_vec_keyed() {
    let elems = vec![
        SomeKeyedStruct {
            elem_1: 123,
            elem_2: None,
            elem_3: true,
        },
        SomeKeyedStruct {
            elem_1: 345,
            elem_2: Some(String::from("Hello")),
            elem_3: false,
        },
    ];

    let query = SomeKeyedStructInserter::from(elems).build();
    assert_eq!(
        &query.sql(),
        &r#"INSERT INTO "keyed_test_table" (elem_1,elem_2,"renamed_elem_3") SELECT * FROM UNNEST ($1::integer[],$2::text[],$3::bool[]) ON CONFLICT ("renamed_elem_3") DO UPDATE SET elem_1=excluded.elem_1,elem_2=excluded.elem_2"#
    );
}

#[test]
fn test_from_vec_all_keyed() {
    let elems = vec![
        SomeAllKeyedStruct {
            elem_1: 123,
            elem_2: None,
            elem_3: true,
        },
        SomeAllKeyedStruct {
            elem_1: 345,
            elem_2: Some(String::from("Hello")),
            elem_3: false,
        },
    ];

    let query = SomeAllKeyedStructInserter::from(elems).build();
    assert_eq!(
        &query.sql(),
        &r#"INSERT INTO "all_keyed_test_table" (elem_1,elem_2,"renamed_elem_3") SELECT * FROM UNNEST ($1::integer[],$2::text[],$3::bool[]) ON CONFLICT (elem_1,elem_2,"renamed_elem_3") DO NOTHING"#
    );
}
