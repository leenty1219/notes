---
title: "isStoredInExternalRecord"
path: /documentation/coredata/nspropertydescription/isstoredinexternalrecord
url: https://developer.apple.com/documentation/coredata/nspropertydescription/isstoredinexternalrecord
kind: property
module: Core Data
platforms: "iOS 3.0+ (deprecated 11.0), iPadOS 3.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.13), tvOS (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# isStoredInExternalRecord

*Instance Property*

A Boolean value that indicates whether to write the property’s data in an external record file that corresponds to the managed object.

**Availability:** iOS 3.0+ (deprecated 11.0), iPadOS 3.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.13), tvOS (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```swift
var isStoredInExternalRecord: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the property data should be written out in an external record file corresponding to the managed object, otherwise [`false`](../../swift/false.md). For additional information, see [Core Data Spotlight Integration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/SpotlightCoreData/Introduction/introSpotlightCoreData.html#//apple_ref/doc/uid/TP40008065).

### Special Considerations

This property has no effect on iOS.

## See Also

### Specifying Spotlight Support

- [`isIndexedBySpotlight`](isindexedbyspotlight.md) — A Boolean value that indicates whether Core Data adds the property’s value to the Core Spotlight index.
