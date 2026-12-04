---
title: "className(for:)"
path: /documentation/foundation/nskeyedarchiver/classname(for:)-swift.method
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/classname(for:)-swift.method
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# className(for:)

*Instance Method*

Returns the class name with which this archiver encodes instances of a given class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func className(for cls: AnyClass) -> String?
```

## Parameters

- `cls`: The class for which to determine the translation mapping.

## Return Value

The class name with which the receiver encodes instances of `cls`. Returns `nil` if the receiver does not have a translation mapping for `cls`. The class’s separate translation map is not searched.

## See Also

### Managing Classes and Class Names

- [`setClassName(_:for:)`](setclassname(__for_)-swift.type.method~74ceb9.md) — Sets a global translation mapping to encode instances of a given class with the provided name, rather than their real name.
- [`className(for:)`](classname(for_)-swift.type.method~965e5a.md) — Returns the class name with which the archiver class encodes instances of a given class.
- [`setClassName(_:for:)`](setclassname(__for_)-swift.method~b358f2.md) — Sets a mapping for this archiver to encode instances of a given class with the provided name, rather than their real name.
