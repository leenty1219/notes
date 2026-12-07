---
title: "propertyList(for:)"
path: /documentation/avfoundation/avtextstylerule/propertylist(for:)
url: https://developer.apple.com/documentation/avfoundation/avtextstylerule/propertylist(for:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# propertyList(for:)

*Type Method*

Converts one or more text style rules into a serializable property list object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class func propertyList(for textStyleRules: [AVTextStyleRule]) -> Any
```

## Parameters

- `textStyleRules`: An array of `AVTextStyleRule` objects to write to the property list.

## Return Value

A property-list object that you can pass to the [`PropertyListSerialization`](../../foundation/propertylistserialization.md) serialization routines.

## Discussion

The property-list object returned by this method can be written to disk and stored persistently.
