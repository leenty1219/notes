---
title: "values(forAttributes:)"
path: /documentation/foundation/nsmetadataitem/values(forattributes:)
url: https://developer.apple.com/documentation/foundation/nsmetadataitem/values(forattributes:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# values(forAttributes:)

*Instance Method*

Returns a dictionary containing the key-value pairs for the attribute names specified by a given array of keys.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func values(forAttributes keys: [String]) -> [String : Any]?
```

## Parameters

- `keys`: An array containing `NSString` objects that specify the names of a metadata attributes. See the “Constants” section for a list of possible keys.

## Return Value

A dictionary containing the key-value pairs for the attribute names specified by `keys`.

## See Also

### Getting Item Attributes

- [`attributes`](attributes.md) — An array containing the attribute keys for the metadata item’s values.
- [`value(forAttribute:)`](value(forattribute_)~46edc2.md) — Returns the receiver’s metadata attribute name specified by a given key.
