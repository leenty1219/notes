---
title: "NSMetadataQueryAccessibleUbiquitousExternalDocumentsScope"
path: /documentation/foundation/nsmetadataqueryaccessibleubiquitousexternaldocumentsscope
url: https://developer.apple.com/documentation/foundation/nsmetadataqueryaccessibleubiquitousexternaldocumentsscope
kind: var
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMetadataQueryAccessibleUbiquitousExternalDocumentsScope

*Global Variable*

Search for documents outside the app’s container. This search can locate iCloud documents that the user previously opened using a document picker view controller. This lets your app access the documents again without requiring direct user interaction. The result’s [`NSMetadataItemURLKey`](nsmetadataitemurlkey.md) attributes return security-scoped NSURLs. For more information on working with security-scoped URLs, see [Security-Scoped URLs](nsurl.md#Security-Scoped-URLs) in [`NSURL`](nsurl.md).

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSMetadataQueryAccessibleUbiquitousExternalDocumentsScope: String
```

## See Also

### Constants

- [`NSMetadataQueryUserHomeScope`](nsmetadataqueryuserhomescope.md) — Search the user’s home directory.
- [`NSMetadataQueryLocalComputerScope`](nsmetadataquerylocalcomputerscope.md) — Search all local mounted volumes, including the user home directory. The user’s home directory is searched even if it is a remote volume.
- [`NSMetadataQueryNetworkScope`](nsmetadataquerynetworkscope.md) — Search all user-mounted remote volumes.
- [`NSMetadataQueryUbiquitousDocumentsScope`](nsmetadataqueryubiquitousdocumentsscope.md) — Search all files in the `Documents` directories of the app’s iCloud container directories.
- [`NSMetadataQueryUbiquitousDataScope`](nsmetadataqueryubiquitousdatascope.md) — Search all files not in the `Documents` directories of the app’s iCloud container directories.
- [`NSMetadataQueryIndexedLocalComputerScope`](nsmetadataqueryindexedlocalcomputerscope.md) — Search all indexed local mounted volumes including the current user’s home directory (even if the home directory is remote).
- [`NSMetadataQueryIndexedNetworkScope`](nsmetadataqueryindexednetworkscope.md) — Search all indexed user-mounted remote volumes.
