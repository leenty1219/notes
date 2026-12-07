---
title: "creationDate"
path: /documentation/avfoundation/avasset/creationdate
url: https://developer.apple.com/documentation/avfoundation/avasset/creationdate
kind: property
module: AVFoundation
platforms: "iOS 5.0+ (deprecated 16.0), iPadOS 5.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.8+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# creationDate

*Instance Property*

A metadata item that indicates the asset’s creation date.

**Availability:** iOS 5.0+ (deprecated 16.0), iPadOS 5.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.8+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
var creationDate: AVMetadataItem? { get }
```

## Discussion

If the asset contains metadata that the framework can convert to an [`NSDate`](../../foundation/nsdate.md), you can retrieve it from the metadata item using its [`dateValue`](../avmetadataitem/datevalue.md) property. Otherwise, you retrieve it as a string by using the metadata item’s [`stringValue`](../avmetadataitem/stringvalue.md) property.

This property value is `nil` if no creation date metadata exists.
