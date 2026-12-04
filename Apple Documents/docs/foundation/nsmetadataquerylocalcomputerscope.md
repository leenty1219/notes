---
title: "NSMetadataQueryLocalComputerScope"
path: /documentation/foundation/nsmetadataquerylocalcomputerscope
url: https://developer.apple.com/documentation/foundation/nsmetadataquerylocalcomputerscope
kind: var
module: Foundation
platforms: "macOS 10.4+"
---

# NSMetadataQueryLocalComputerScope

*Global Variable*

Search all local mounted volumes, including the user home directory. The user’s home directory is searched even if it is a remote volume.

**Availability:** macOS 10.4+

```swift
let NSMetadataQueryLocalComputerScope: String
```

## See Also

### Constants

- [`NSMetadataQueryUserHomeScope`](nsmetadataqueryuserhomescope.md) — Search the user’s home directory.
- [`NSMetadataQueryNetworkScope`](nsmetadataquerynetworkscope.md) — Search all user-mounted remote volumes.
- [`NSMetadataQueryUbiquitousDocumentsScope`](nsmetadataqueryubiquitousdocumentsscope.md) — Search all files in the `Documents` directories of the app’s iCloud container directories.
- [`NSMetadataQueryUbiquitousDataScope`](nsmetadataqueryubiquitousdatascope.md) — Search all files not in the `Documents` directories of the app’s iCloud container directories.
- [`NSMetadataQueryAccessibleUbiquitousExternalDocumentsScope`](nsmetadataqueryaccessibleubiquitousexternaldocumentsscope.md) — Search for documents outside the app’s container. This search can locate iCloud documents that the user previously opened using a document picker view controller. This lets your app access the documents again without requiring direct use...
- [`NSMetadataQueryIndexedLocalComputerScope`](nsmetadataqueryindexedlocalcomputerscope.md) — Search all indexed local mounted volumes including the current user’s home directory (even if the home directory is remote).
- [`NSMetadataQueryIndexedNetworkScope`](nsmetadataqueryindexednetworkscope.md) — Search all indexed user-mounted remote volumes.
