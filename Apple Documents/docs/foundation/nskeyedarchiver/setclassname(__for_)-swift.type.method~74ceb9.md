---
title: "setClassName(_:for:)"
path: /documentation/foundation/nskeyedarchiver/setclassname(_:for:)-swift.type.method
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/setclassname(_:for:)-swift.type.method
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setClassName(_:for:)

*Type Method*

Sets a global translation mapping to encode instances of a given class with the provided name, rather than their real name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func setClassName(_ codedName: String?, for cls: AnyClass)
```

## Parameters

- `codedName`: The name of the class that `NSKeyedArchiver` uses in place of `cls`.
- `cls`: The class for which to set up a translation mapping.

## Discussion

When encoding, an archiver consults its own translation map before using the class’ translation map.

## See Also

### Managing Classes and Class Names

- [`className(for:)`](classname(for_)-swift.type.method~965e5a.md) — Returns the class name with which the archiver class encodes instances of a given class.
- [`setClassName(_:for:)`](setclassname(__for_)-swift.method~b358f2.md) — Sets a mapping for this archiver to encode instances of a given class with the provided name, rather than their real name.
- [`className(for:)`](classname(for_)-swift.method~0bf27c.md) — Returns the class name with which this archiver encodes instances of a given class.
