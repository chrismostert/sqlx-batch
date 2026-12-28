CREATE TABLE more_types_test_table(
    id UUID PRIMARY KEY,
    optional_id UUID,
    date DATE NOT NULL,
    optional_date DATE,
    time TIME NOT NULL,
    optional_time TIME,
    datetime TIMESTAMP NOT NULL,
    optional_datetime TIMESTAMP
);
