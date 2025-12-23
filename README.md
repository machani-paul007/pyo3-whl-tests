### Test with Python 3.13 (works)
```
uv venv --python 3.13
source .venv/bin/activate
uv pip install vendor/pandas-2.3.3-cp314-cp314-manylinux_2_24_x86_64.manylinux_2_28_x86_64.whl --force-reinstall
cargo run
```

### Test with Python 3.14 (fails)
```
deactivate && rm -rf .venv
uv venv --python 3.14
source .venv/bin/activate
uv pip install vendor/pandas-2.3.3-cp314-cp314-manylinux_2_24_x86_64.manylinux_2_28_x86_64.whl --force-reinstall
cargo run
```