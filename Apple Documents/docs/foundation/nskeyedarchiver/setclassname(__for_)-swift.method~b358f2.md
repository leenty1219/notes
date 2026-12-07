---
title: "setClassName(_:for:)"
path: /documentation/foundation/nskeyedarchiver/setclassname(_:for:)-swift.method
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/setclassname(_:for:)-swift.method
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setClassName(_:for:)

*Instance Method*

Sets a mapping for this archiver to encode instances of a given class with the provided name, rather than their real name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setClassName(_ codedName: String?, for cls: AnyClass)
```

## Parameters

- `codedName`: The name of the class that the receiver uses uses in place of `cls`.
- `cls`: The class for which to set up a translation mapping.

## Discussion

When encoding, the receiver’s translation map overrides any translation that may also be present in the class’s map.

## See Also

### Managing Classes and Class Names

- [`setClassName(_:for:)`](setclassname(__for_)-swift.type.method~74ceb9.md) — Sets a global translation mapping to encode instances of a given class with the provided name, rather than their real name.
- [`className(for:)`](classname(for_)-swift.type.method~965e5a.md) — Returns the class name with which the archiver class encodes instances of a given class.
- [`className(for:)`](classname(for_)-swift.method~0bf27c.md) — Returns the class name with which this archiver encodes instances of a given class.
