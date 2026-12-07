---
title: "value(forAttribute:)"
path: /documentation/foundation/nsmetadataitem/value(forattribute:)
url: https://developer.apple.com/documentation/foundation/nsmetadataitem/value(forattribute:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(forAttribute:)

*Instance Method*

Returns the receiver’s metadata attribute name specified by a given key.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(forAttribute key: String) -> Any?
```

## Parameters

- `key`: The name of a metadata attribute. See the “Constants” section for a list of possible keys.

## Return Value

The receiver’s metadata attribute name specified by `key`.

## See Also

### Getting Item Attributes

- [`attributes`](attributes.md) — An array containing the attribute keys for the metadata item’s values.
- [`values(forAttributes:)`](values(forattributes_)~f26713.md) — Returns a dictionary containing the key-value pairs for the attribute names specified by a given array of keys.
