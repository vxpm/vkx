generate:
    uv sync --directory generator
    uv run --directory generator src/main.py ../vkx
    cd vkx && cargo fmt
