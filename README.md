# PS1 — TwistedMetal2

GamePKG port maintained by Centrexity. Package recipe: [twisted-metal-2/](twisted-metal-2/).
Package ID: `com.sirdorksalot.tm2`. Credits, upstream attribution and licenses remain
in the package and integration directories.

This repository begins with an exact copy of the selected public source from
[GamePKG_Ports at 3ee08c444664](https://github.com/centrexity/GamePKG_Ports/tree/3ee08c4446646c2242edde7bab3368a7eb444f6b/twisted-metal-2).
Earlier history remains in that repository. `migration.json` records the source
revision and hashes of the imported files. The existing package layout is kept
so relative paths and game initialization are unchanged.

## Build and services

Use the GamePKG app to verify, build and launch signed packages. Maintainers can
pack `twisted-metal-2/` with `gamepkg pack twisted-metal-2 --key /path/to/creator.key -o /tmp/twisted-metal-2.gamepkg`.
Use the established publisher key identified in `creator-identity.json` for
updates; do not generate a replacement identity for releases.

Game crates remain dependency-free. System access belongs to the audited
[GamePKG service SDK](https://github.com/centrexity/GamePKG/blob/main/docs/PORT_SERVICES.md).
Port-specific migration inputs, where present, remain under
`host-integration/engines/twisted-metal-2/`; they are not a separate trusted engine or
a completed migration. Existing native-service and gameplay limitations remain.
A repository split does not establish native build or gameplay qualification.

## Catalog and releases

The shared catalog and historical releases remain in
[GamePKG_Ports](https://github.com/centrexity/GamePKG_Ports). Existing manifest
update URLs and package versions are preserved until a separately authorized
release migration supplies real replacement assets. No release is created by
this split. Supply any required original game data yourself; ROMs, private
verification data, saves and credentials are not included in this import.
