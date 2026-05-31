//! Integration test for the DuckDB HTTP interface (docs/22, task T2 DoD).
//!
//! Requires a DuckDB CLI with the `httpserver` community extension available. It is `#[ignore]`d
//! by default so the suite stays green in environments without DuckDB; run explicitly with:
//!
//! ```bash
//! DUCKDB_BIN=duckdb cargo test -p gjrs-core --test duckdb_roundtrip -- --ignored
//! ```
//!
//! On Windows, set `DUCKDB_BIN` to the path of `duckdb.exe` (or have it on `PATH`).

use gjrs_core::infrastructure::duckdb::DuckdbServer;

#[tokio::test]
#[ignore = "requires a local DuckDB CLI with the httpserver extension"]
async fn select_one_and_crud_roundtrip() {
    let dir = std::env::temp_dir().join(format!("gjrs-duckdb-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let mut server = DuckdbServer::connect_or_start(&dir)
        .await
        .expect("start DuckDB server");
    let client = server.client();

    // SELECT 1
    let rs = client.query("SELECT 1 AS one").await.expect("select 1");
    assert_eq!(rs.rows.len(), 1);

    // CREATE / INSERT / SELECT round-trip
    client
        .execute("CREATE TABLE t (id INTEGER, name VARCHAR)")
        .await
        .expect("create");
    client
        .execute("INSERT INTO t VALUES (1, 'alpha'), (2, 'beta')")
        .await
        .expect("insert");
    let rs = client
        .query("SELECT id, name FROM t ORDER BY id")
        .await
        .expect("select");
    assert_eq!(rs.rows.len(), 2);

    server.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
}
