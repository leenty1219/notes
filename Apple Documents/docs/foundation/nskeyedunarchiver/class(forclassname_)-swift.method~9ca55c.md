---
title: "class(forClassName:)"
path: /documentation/foundation/nskeyedunarchiver/class(forclassname:)-swift.method
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/class(forclassname:)-swift.method
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# class(forClassName:)

*Instance Method*

Returns the class from which this unarchiver instantiates an encoded object with a given class name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func `class`(forClassName codedName: String) -> AnyClass?
```

## Parameters

- `codedName`: The name of a class.

## Return Value

The class from which the receiver instantiates an encoded object with the class name `codedName`. Returns `nil` if the receiver does not have a translation mapping for `codedName`.

## Discussion

The class’s separate translation map is not searched.

## See Also

### Managing Class Names

- [`setClass(_:forClassName:)`](setclass(__forclassname_)-swift.type.method~876781.md) — Sets a global translation mapping to decode objects encoded with a given class name as instances of a given class instead.
- [`class(forClassName:)`](class(forclassname_)-swift.type.method~5622a3.md) — Returns the class from which this unarchiver instantiates an encoded object with a given class name.
- [`setClass(_:forClassName:)`](setclass(__forclassname_)-swift.method~68be5f.md) — Sets a translation mapping on this unarchiver to decode objects encoded with a given class name as instances of a given class instead.
