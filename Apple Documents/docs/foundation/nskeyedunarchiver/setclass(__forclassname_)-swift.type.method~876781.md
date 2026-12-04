---
title: "setClass(_:forClassName:)"
path: /documentation/foundation/nskeyedunarchiver/setclass(_:forclassname:)-swift.type.method
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/setclass(_:forclassname:)-swift.type.method
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setClass(_:forClassName:)

*Type Method*

Sets a global translation mapping to decode objects encoded with a given class name as instances of a given class instead.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func setClass(_ cls: AnyClass?, forClassName codedName: String)
```

## Parameters

- `cls`: The class with which to replace instances of the class named `codedName`.
- `codedName`: The ostensible name of a class in an archive.

## Discussion

When decoding, the class’s translation mapping is used only if no translation is found first in an instance’s separate translation map.

## See Also

### Managing Class Names

- [`class(forClassName:)`](class(forclassname_)-swift.type.method~5622a3.md) — Returns the class from which this unarchiver instantiates an encoded object with a given class name.
- [`setClass(_:forClassName:)`](setclass(__forclassname_)-swift.method~68be5f.md) — Sets a translation mapping on this unarchiver to decode objects encoded with a given class name as instances of a given class instead.
- [`class(forClassName:)`](class(forclassname_)-swift.method~9ca55c.md) — Returns the class from which this unarchiver instantiates an encoded object with a given class name.
