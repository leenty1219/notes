---
title: "shouldArchiveValue(forKey:)"
path: /documentation/quartzcore/caemittercell/shouldarchivevalue(forkey:)
url: https://developer.apple.com/documentation/quartzcore/caemittercell/shouldarchivevalue(forkey:)
kind: method
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# shouldArchiveValue(forKey:)

*Instance Method*

Returns a Boolean value indicating whether the value for a given key should be archived.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
func shouldArchiveValue(forKey key: String) -> Bool
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Return Value

[`true`](../../swift/true.md) if the specified property should be archived, otherwise [`false`](../../swift/false.md).

## Discussion

The default implementation returns [`true`](../../swift/true.md). This method is called by the object’s implementation of `encodeWithCoder:`.

## See Also

### Using Key-Value Coding Extensions

- [`defaultValue(forKey:)`](defaultvalue(forkey_)~55bd2c.md) — Returns the default value of the property with the specified key.
