use sqlx::Execute;
use sqlx_batch::BatchInserter;

#[derive(BatchInserter)]
#[pgtable = "numeric_types_test_table"]
struct NumericStruct {
    small: i16,
    optional_small: Option<i16>,
    int: i32,
    optional_int: Option<i32>,
    big: i64,
    optional_big: Option<i64>,
    single: f32,
    optional_single: Option<f32>,
    double: f64,
    optional_double: Option<f64>,
}

// The non-optional fields are type checked by `sqlx::query!`, so a wrong mapping
// for those fails to compile. The `Option` fields are cast, which disables that
// check, so for those the SQL assertion below is what guards the mapping.
#[test]
fn test_pg_mapping_numeric_types() {
    let elems = vec![
        NumericStruct {
            small: i16::MAX,
            optional_small: Some(i16::MAX),
            int: i32::MAX,
            optional_int: Some(i32::MAX),
            big: i64::MAX,
            optional_big: Some(i64::MAX),
            single: 1.5,
            optional_single: Some(1.5),
            double: 2.5,
            optional_double: Some(2.5),
        },
        NumericStruct {
            small: 1,
            optional_small: None,
            int: 2,
            optional_int: None,
            big: 3,
            optional_big: None,
            single: 4.5,
            optional_single: None,
            double: 5.5,
            optional_double: None,
        },
    ];

    let query = NumericStructInserter::from(elems).build();
    assert_eq!(
        &query.sql(),
        &r#"INSERT INTO "numeric_types_test_table" (small,optional_small,int,optional_int,big,optional_big,single,optional_single,double,optional_double) SELECT * FROM UNNEST ($1::smallint[],$2::smallint[],$3::integer[],$4::integer[],$5::bigint[],$6::bigint[],$7::real[],$8::real[],$9::float[],$10::float[])"#
    );
}
