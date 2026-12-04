---
title: "dictionaryRepresentation()"
path: /documentation/foundation/nsmaptable/dictionaryrepresentation()
url: https://developer.apple.com/documentation/foundation/nsmaptable/dictionaryrepresentation()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryRepresentation()

*Instance Method*

Returns a dictionary representation of the map table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dictionaryRepresentation() -> [AnyHashable : ObjectType]
```

## Return Value

A dictionary representation of the map table.

## Discussion

The map table’s values and keys must conform to all the requirements specified in [`setObject(_:forKey:)`](../nsmutabledictionary/setobject(__forkey_)~4e79f7.md) in [`NSMutableDictionary`](../nsmutabledictionary.md).
