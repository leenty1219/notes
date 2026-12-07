---
title: "kCMMetadataKeySpace_ISOUserData"
path: /documentation/coremedia/kcmmetadatakeyspace_isouserdata
url: https://developer.apple.com/documentation/coremedia/kcmmetadatakeyspace_isouserdata
kind: var
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMMetadataKeySpace_ISOUserData

*Global Variable*

Metadata keyspace for MPEG-4 User Data keys.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMMetadataKeySpace_ISOUserData: CFString
```

## Discussion

This keyspace defines its key values to be expressed as `OSType`s (a.k.a. `FourCharCode`s). As such, keys must be four bytes in length.

## See Also

### Constants

- [`kCMMetadataKeySpace_QuickTimeUserData`](kcmmetadatakeyspace_quicktimeuserdata.md) — Metadata keyspace for QuickTime User Data keys.
- [`kCMMetadataKeySpace_QuickTimeMetadata`](kcmmetadatakeyspace_quicktimemetadata.md) — Metadata keyspace for QuickTime Metadata keys.
- [`kCMMetadataKeySpace_iTunes`](kcmmetadatakeyspace_itunes.md) — Metadata keyspace for iTunes keys.
- [`kCMMetadataKeySpace_ID3`](kcmmetadatakeyspace_id3.md) — Metadata keyspace for ID3 keys.
- [`kCMMetadataKeySpace_Icy`](kcmmetadatakeyspace_icy.md) — Metadata keyspace for ShoutCast keys.
- [`kCMMetadataKeySpace_HLSDateRange`](kcmmetadatakeyspace_hlsdaterange.md) — Metadata keyspace for HLS DateRange tags.
