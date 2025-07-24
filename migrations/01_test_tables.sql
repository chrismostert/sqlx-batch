CREATE TABLE test_table(
    elem_1 INTEGER NOT NULL,
    elem_2 TEXT,
    renamed_elem_3 BOOLEAN
);

CREATE TABLE keyed_test_table(
    elem_1 INTEGER NOT NULL,
    elem_2 TEXT,
    renamed_elem_3 BOOLEAN PRIMARY KEY
);

CREATE TABLE all_keyed_test_table(
    elem_1 INTEGER NOT NULL,
    elem_2 TEXT,
    renamed_elem_3 BOOLEAN,
    PRIMARY KEY(elem_1, elem_2, renamed_elem_3)
);