---
title: "attributes"
path: /documentation/foundation/nsmetadataitem/attributes
url: https://developer.apple.com/documentation/foundation/nsmetadataitem/attributes
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attributes

*Instance Property*

An array containing the attribute keys for the metadata item’s values.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var attributes: [String] { get }
```

## Discussion

This property contains an array of attribute keys, representing the values available from this metadata item. For a list of possible keys, see `Attribute Keys`.

## See Also

### Getting Item Attributes

- [`value(forAttribute:)`](value(forattribute_)~46edc2.md) — Returns the receiver’s metadata attribute name specified by a given key.
- [`values(forAttributes:)`](values(forattributes_)~f26713.md) — Returns a dictionary containing the key-value pairs for the attribute names specified by a given array of keys.
