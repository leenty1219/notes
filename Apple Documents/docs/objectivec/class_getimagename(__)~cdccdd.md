---
title: "class_getImageName(_:)"
path: /documentation/objectivec/class_getimagename(_:)
url: https://developer.apple.com/documentation/objectivec/class_getimagename(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# class_getImageName(_:)

*Function*

Returns the name of the dynamic library a class originated from.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func class_getImageName(_ cls: AnyClass?) -> UnsafePointer<CChar>?
```

## Parameters

- `cls`: The class you are inquiring about.

## Return Value

A C string representing the name of the library containing the `cls` class.

## See Also

### Working with Libraries

- [`objc_copyImageNames(_:)`](objc_copyimagenames(__)~87550c.md) — Returns the names of all the loaded Objective-C frameworks and dynamic libraries.
- [`objc_copyClassNamesForImage(_:_:)`](objc_copyclassnamesforimage(____)~5113b5.md) — Returns the names of all the classes within a specified library or framework.
