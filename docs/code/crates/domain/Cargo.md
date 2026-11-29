# Domain crate manifest

A crate is a compilation unit. The package name identifies it, edition selects language rules, publish=false prevents accidental publication, and unsafe_code=forbid disallows unsafe blocks. Rebuild this manifest and run cargo test -p agentbell-domain. Do not add dependencies without explaining their security and maintenance costs.
