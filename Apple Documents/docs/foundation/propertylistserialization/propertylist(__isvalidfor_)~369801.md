---
title: "propertyList(_:isValidFor:)"
path: /documentation/foundation/propertylistserialization/propertylist(_:isvalidfor:)
url: https://developer.apple.com/documentation/foundation/propertylistserialization/propertylist(_:isvalidfor:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# propertyList(_:isValidFor:)

*Type Method*

Returns a Boolean value that indicates whether a given property list is valid for a given format.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func propertyList(_ plist: Any, isValidFor format: PropertyListSerialization.PropertyListFormat) -> Bool
```

## Parameters

- `plist`: A property list object.
- `format`: A property list format. For possible values, see [`PropertyListSerialization.PropertyListFormat`](propertylistformat.md).

## Return Value

[`true`](../../swift/true.md) if `plist` is a valid property list in format `format`, otherwise [`false`](../../swift/false.md).
