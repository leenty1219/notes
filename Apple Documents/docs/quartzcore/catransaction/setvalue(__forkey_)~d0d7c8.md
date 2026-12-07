---
title: "setValue(_:forKey:)"
path: /documentation/quartzcore/catransaction/setvalue(_:forkey:)
url: https://developer.apple.com/documentation/quartzcore/catransaction/setvalue(_:forkey:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setValue(_:forKey:)

*Type Method*

Sets the arbitrary keyed-data for the specified key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func setValue(_ anObject: Any?, forKey key: String)
```

## Parameters

- `anObject`: The value for the key identified by `key`.
- `key`: The name of one of the receiver’s properties.

## Discussion

Nested transactions have nested data scope; setting a key always sets it in the innermost scope.

## See Also

### Getting and Setting Transaction Properties

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the arbitrary keyed-data specified by the given key.
