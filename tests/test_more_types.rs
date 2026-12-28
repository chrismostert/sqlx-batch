use sqlx::types::chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use sqlx::types::Uuid;
use sqlx::Execute;
use sqlx_batch::BatchInserter;

#[derive(BatchInserter)]
#[pgtable = "more_types_test_table"]
struct MoreTypesStruct {
    #[key]
    id: Uuid,
    optional_id: Option<Uuid>,
    date: NaiveDate,
    optional_date: Option<NaiveDate>,
    time: NaiveTime,
    optional_time: Option<NaiveTime>,
    datetime: NaiveDateTime,
    optional_datetime: Option<NaiveDateTime>,
}

fn date() -> NaiveDate {
    NaiveDate::from_ymd_opt(2025, 7, 24).unwrap()
}

fn time() -> NaiveTime {
    NaiveTime::from_hms_opt(13, 6, 9).unwrap()
}

fn elems() -> Vec<MoreTypesStruct> {
    vec![
        MoreTypesStruct {
            id: Uuid::from_u128(1),
            optional_id: Some(Uuid::from_u128(2)),
            date: date(),
            optional_date: Some(date()),
            time: time(),
            optional_time: Some(time()),
            datetime: date().and_time(time()),
            optional_datetime: Some(date().and_time(time())),
        },
        MoreTypesStruct {
            id: Uuid::from_u128(3),
            optional_id: None,
            date: date(),
            optional_date: None,
            time: time(),
            optional_time: None,
            datetime: date().and_time(time()),
            optional_datetime: None,
        },
    ]
}

#[test]
fn test_from_vec_more_types() {
    let datetime = date().and_time(time());

    assert_eq!(
        MoreTypesStructInserter::from(elems()),
        MoreTypesStructInserter {
            id: vec![Uuid::from_u128(1), Uuid::from_u128(3)],
            optional_id: vec![Some(Uuid::from_u128(2)), None],
            date: vec![date(), date()],
            optional_date: vec![Some(date()), None],
            time: vec![time(), time()],
            optional_time: vec![Some(time()), None],
            datetime: vec![datetime, datetime],
            optional_datetime: vec![Some(datetime), None],
        }
    );
}

#[test]
fn test_pg_mapping_more_types() {
    let query = MoreTypesStructInserter::from(elems()).build();
    assert_eq!(
        &query.sql(),
        &r#"INSERT INTO "more_types_test_table" (id,optional_id,date,optional_date,time,optional_time,datetime,optional_datetime) SELECT * FROM UNNEST ($1::uuid[],$2::uuid[],$3::date[],$4::date[],$5::time[],$6::time[],$7::timestamp[],$8::timestamp[]) ON CONFLICT (id) DO UPDATE SET optional_id=excluded.optional_id,date=excluded.date,optional_date=excluded.optional_date,time=excluded.time,optional_time=excluded.optional_time,datetime=excluded.datetime,optional_datetime=excluded.optional_datetime"#
    );
}
