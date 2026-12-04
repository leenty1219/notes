---
title: "className(for:)"
path: /documentation/foundation/nskeyedarchiver/classname(for:)-swift.type.method
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/classname(for:)-swift.type.method
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# className(for:)

*Type Method*

Returns the class name with which the archiver class encodes instances of a given class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func className(for cls: AnyClass) -> String?
```

## Parameters

- `cls`: The class for which to determine the translation mapping.

## Return Value

The class name with which [`NSKeyedArchiver`](../nskeyedarchiver.md) encodes instances of `cls`. Returns `nil` if [`NSKeyedArchiver`](../nskeyedarchiver.md) does not have a translation mapping for `cls`.

## See Also

### Managing Classes and Class Names

- [`setClassName(_:for:)`](setclassname(__for_)-swift.type.method~74ceb9.md) — Sets a global translation mapping to encode instances of a given class with the provided name, rather than their real name.
- [`setClassName(_:for:)`](setclassname(__for_)-swift.method~b358f2.md) — Sets a mapping for this archiver to encode instances of a given class with the provided name, rather than their real name.
- [`className(for:)`](classname(for_)-swift.method~0bf27c.md) — Returns the class name with which this archiver encodes instances of a given class.
