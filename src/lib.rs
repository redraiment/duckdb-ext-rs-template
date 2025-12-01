use duckdb::core::DataChunkHandle;
use duckdb::core::Inserter;
use duckdb::core::LogicalTypeHandle;
use duckdb::core::LogicalTypeId;
use duckdb::vtab::BindInfo;
use duckdb::vtab::InitInfo;
use duckdb::vtab::TableFunctionInfo;
use duckdb::vtab::VTab;
use duckdb::Connection;
use duckdb_ext_macros::duckdb_extension;
use std::error::Error;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

#[repr(C)]
pub(crate) struct QuackBindData {
    name: String,
}

#[repr(C)]
pub(crate) struct QuackInitData {
    done: AtomicBool,
}

struct QuackTableFunction;

impl VTab for QuackTableFunction {
    type InitData = QuackInitData;
    type BindData = QuackBindData;

    fn bind(bind: &BindInfo) -> duckdb::Result<Self::BindData, Box<dyn Error>> {
        bind.add_result_column("🐥", LogicalTypeHandle::from(LogicalTypeId::Varchar));
        Ok(Self::BindData {
            name: bind.get_parameter(0).to_string(),
        })
    }

    fn init(_init: &InitInfo) -> duckdb::Result<Self::InitData, Box<dyn Error>> {
        Ok(Self::InitData {
            done: AtomicBool::new(false),
        })
    }

    fn func(
        func: &TableFunctionInfo<Self>,
        output: &mut DataChunkHandle,
    ) -> duckdb::Result<(), Box<dyn Error>> {
        let bind = func.get_bind_data();
        let init = func.get_init_data();
        if init.done.swap(true, Ordering::Relaxed) {
            output.set_len(0);
        } else {
            let vector = output.flat_vector(0);
            vector.insert(0, format!("Hello {}", bind.name).as_str());
            output.set_len(1);
        }
        Ok(())
    }

    fn parameters() -> Option<Vec<LogicalTypeHandle>> {
        Some(vec![LogicalTypeHandle::from(LogicalTypeId::Varchar)])
    }
}

/// DuckDB extension entry point.
#[duckdb_extension]
pub fn extension_entrypoint(connection: Connection) -> Result<(), Box<dyn Error>> {
    connection.register_table_function::<QuackTableFunction>("quack")?;
    Ok(())
}
