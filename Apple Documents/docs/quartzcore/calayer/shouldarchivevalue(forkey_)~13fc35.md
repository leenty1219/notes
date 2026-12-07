---
title: "shouldArchiveValue(forKey:)"
path: /documentation/quartzcore/calayer/shouldarchivevalue(forkey:)
url: https://developer.apple.com/documentation/quartzcore/calayer/shouldarchivevalue(forkey:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# shouldArchiveValue(forKey:)

*Instance Method*

Returns a Boolean indicating whether the value of the specified key should be archived.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func shouldArchiveValue(forKey key: String) -> Bool
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Return Value

[`true`](../../swift/true.md) if the specified property should be archived or [`false`](../../swift/false.md) if it should not.

## Discussion

The default implementation returns [`true`](../../swift/true.md).

## See Also

### Key-value coding extensions

- [`defaultValue(forKey:)`](defaultvalue(forkey_)~55bd2c.md) — Specifies the default value associated with the specified key.
