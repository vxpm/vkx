head_rev := `git rev-parse HEAD`

update: generate semver

generate: 
    # upgrade vulkan-object
    uv sync --directory generator --upgrade
    # run the generator
    uv run --directory generator src/main.py ../vkx
    # format and check
    cd vkx && cargo fmt
    cd vkx && cargo check

semver:
    # check semver
    cd vkx && cargo semver-checks --release-type minor --baseline-rev {{head_rev}}
