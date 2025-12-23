use pyo3::prelude::*;
use pyo3::types::{PyModule};
use std::ffi::CString;

fn main() {
    println!("=== PyO3 Pandas Test Suite ===\n");
    
    match Python::attach(|py| {
        println!("✓ Python interpreter initialized");
        println!("  Python version: {}", py.version());
        
        // Test 1: Import dependencies
        println!("\n--- Test 1: Import Dependencies ---");
        test_import(py, "numpy")?;
        test_import(py, "pytz")?;
        test_import(py, "dateutil")?;
        
        // Test 2: Import pandas
        println!("\n--- Test 2: Import Pandas ---");
        let pd = match PyModule::import(py, "pandas") {
            Ok(module) => {
                println!("✓ pandas imported successfully");
                
                // Get pandas version
                if let Ok(version) = module.getattr("__version__") {
                    println!("  Pandas version: {}", version);
                }
                module
            }
            Err(e) => {
                println!("✗ pandas import failed");
                println!("  Error: {}", e);
                print_traceback(py, &e);
                return Err(e);
            }
        };
        
        // Test 3: Import pandas C extensions
        println!("\n--- Test 3: Pandas C Extensions ---");
        test_pandas_extension(py, "pandas._libs.lib")?;
        test_pandas_extension(py, "pandas._libs.algos")?;
        test_pandas_extension(py, "pandas._libs.hashtable")?;
        test_pandas_extension(py, "pandas._libs.index")?;
        test_pandas_extension(py, "pandas._libs.internals")?;
        
        // Test 4: Create DataFrame
        println!("\n--- Test 4: Create DataFrame ---");
        test_create_dataframe(py, &pd)?;
        
        // Test 5: DataFrame operations
        println!("\n--- Test 5: DataFrame Operations ---");
        test_dataframe_operations(py, &pd)?;
        
        // Test 6: Series operations
        println!("\n--- Test 6: Series Operations ---");
        test_series_operations(py, &pd)?;
        
        // Test 7: Read/Write operations
        println!("\n--- Test 7: I/O Operations ---");
        test_io_operations(py, &pd)?;
        
        // Test 8: Groupby operations
        println!("\n--- Test 8: GroupBy Operations ---");
        test_groupby(py, &pd)?;
        
        // Test 9: Datetime operations
        println!("\n--- Test 9: DateTime Operations ---");
        test_datetime(py, &pd)?;
        
        // Test 10: Direct Python code execution
        println!("\n--- Test 10: Direct Python Execution ---");
        test_direct_execution(py)?;
        
        // Test 11: Memory and performance test
        println!("\n--- Test 11: Large DataFrame Test ---");
        test_large_dataframe(py, &pd)?;
        
        Ok::<(), PyErr>(())
    }) {
        Ok(_) => println!("\n=== All tests completed successfully ==="),
        Err(e) => {
            eprintln!("\n=== Fatal Error ===");
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}

fn test_import(py: Python, module_name: &str) -> PyResult<()> {
    match PyModule::import(py, module_name) {
        Ok(_) => {
            println!("✓ {} imported successfully", module_name);
            Ok(())
        }
        Err(e) => {
            println!("✗ {} import failed: {}", module_name, e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_pandas_extension(py: Python, module_name: &str) -> PyResult<()> {
    match PyModule::import(py, module_name) {
        Ok(_) => {
            println!("✓ {} loaded successfully", module_name);
            Ok(())
        }
        Err(e) => {
            println!("✗ {} failed to load", module_name);
            println!("  Error: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_create_dataframe(py: Python, pd: &Bound<PyModule>) -> PyResult<()> {
    let code = r#"
import pandas as pd
import numpy as np

# Create DataFrame with various data types
df = pd.DataFrame({
    'integers': [1, 2, 3, 4, 5],
    'floats': [1.1, 2.2, 3.3, 4.4, 5.5],
    'strings': ['a', 'b', 'c', 'd', 'e'],
    'booleans': [True, False, True, False, True]
})

print("DataFrame created:")
print(df)
print(f"\nShape: {df.shape}")
print(f"Dtypes:\n{df.dtypes}")
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ DataFrame creation successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ DataFrame creation failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_dataframe_operations(py: Python, pd: &Bound<PyModule>) -> PyResult<()> {
    let code = r#"
import pandas as pd
import numpy as np

df = pd.DataFrame({
    'A': [1, 2, 3, 4, 5],
    'B': [10, 20, 30, 40, 50],
    'C': [100, 200, 300, 400, 500]
})

# Test various operations
print("Sum:", df['A'].sum())
print("Mean:", df['B'].mean())
print("Max:", df['C'].max())

# Test selection
subset = df[df['A'] > 2]
print(f"Filtered rows: {len(subset)}")

# Test column operations
df['D'] = df['A'] + df['B']
print(f"New column created: {df['D'].tolist()}")
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ DataFrame operations successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ DataFrame operations failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_series_operations(py: Python, pd: &Bound<PyModule>) -> PyResult<()> {
    let code = r#"
import pandas as pd

s = pd.Series([1, 2, 3, 4, 5], name='test_series')
print("Series created:", s.name)
print("Sum:", s.sum())
print("Mean:", s.mean())
print("Std:", s.std())

# Test string operations
s_str = pd.Series(['hello', 'world', 'pandas', 'test'])
print("String upper:", s_str.str.upper().tolist())
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ Series operations successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ Series operations failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_io_operations(py: Python, pd: &Bound<PyModule>) -> PyResult<()> {
    let code = r#"
import pandas as pd
import tempfile
import os

df = pd.DataFrame({
    'A': [1, 2, 3],
    'B': [4, 5, 6]
})

# Test CSV
with tempfile.NamedTemporaryFile(mode='w', suffix='.csv', delete=False) as f:
    csv_path = f.name
    
df.to_csv(csv_path, index=False)
df_read = pd.read_csv(csv_path)
print(f"CSV round-trip successful: {df.equals(df_read)}")
os.unlink(csv_path)

# Test JSON
json_str = df.to_json()
df_from_json = pd.read_json(json_str)
print(f"JSON conversion successful: {len(df_from_json) == len(df)}")
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ I/O operations successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ I/O operations failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_groupby(py: Python, pd: &Bound<PyModule>) -> PyResult<()> {
    let code = r#"
import pandas as pd

df = pd.DataFrame({
    'category': ['A', 'B', 'A', 'B', 'A'],
    'values': [10, 20, 30, 40, 50]
})

grouped = df.groupby('category')['values'].sum()
print("GroupBy result:")
print(grouped)
print(f"Groups: {grouped.index.tolist()}")
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ GroupBy operations successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ GroupBy operations failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_datetime(py: Python, pd: &Bound<PyModule>) -> PyResult<()> {
    let code = r#"
import pandas as pd

dates = pd.date_range('2024-01-01', periods=5, freq='D')
print("Date range created:")
print(dates)

df = pd.DataFrame({
    'date': dates,
    'value': [1, 2, 3, 4, 5]
})

df['year'] = df['date'].dt.year
df['month'] = df['date'].dt.month
print(f"DateTime operations successful: {df['year'].tolist()}")
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ DateTime operations successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ DateTime operations failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_direct_execution(py: Python) -> PyResult<()> {
    let code = r#"
import pandas as pd
import sys

print(f"Pandas location: {pd.__file__}")
print(f"Python executable: {sys.executable}")
print(f"Python path: {sys.path[:3]}")

# Test that all core components are accessible
from pandas import DataFrame, Series
from pandas._libs import lib
print("✓ All core pandas components accessible")
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ Direct execution successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ Direct execution failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn test_large_dataframe(py: Python, pd: &Bound<PyModule>) -> PyResult<()> {
    let code = r#"
import pandas as pd
import numpy as np

# Create a larger DataFrame
n_rows = 10000
df = pd.DataFrame({
    'A': np.random.randn(n_rows),
    'B': np.random.randint(0, 100, n_rows),
    'C': np.random.choice(['X', 'Y', 'Z'], n_rows)
})

print(f"Large DataFrame created: {df.shape}")
print(f"Memory usage: {df.memory_usage(deep=True).sum() / 1024:.2f} KB")

# Perform operations
result = df.groupby('C')['A'].agg(['mean', 'std', 'count'])
print(f"Aggregation successful: {len(result)} groups")
"#;
    
    match py.run(&CString::new(code).unwrap(), None, None) {
        Ok(_) => {
            println!("✓ Large DataFrame test successful");
            Ok(())
        }
        Err(e) => {
            println!("✗ Large DataFrame test failed: {}", e);
            print_traceback(py, &e);
            Err(e)
        }
    }
}

fn print_traceback(py: Python, err: &PyErr) {
    if let Some(traceback) = err.traceback(py) {
        if let Ok(tb_str) = traceback.format() {
            println!("\n  Traceback:\n{}", tb_str);
        }
    }
}
