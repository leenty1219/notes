---
title: "objc_copyClassNamesForImage(_:_:)"
path: /documentation/objectivec/objc_copyclassnamesforimage(_:_:)
url: https://developer.apple.com/documentation/objectivec/objc_copyclassnamesforimage(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_copyClassNamesForImage(_:_:)

*Function*

Returns the names of all the classes within a specified library or framework.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_copyClassNamesForImage(_ image: UnsafePointer<CChar>, _ outCount: UnsafeMutablePointer<UInt32>?) -> UnsafeMutablePointer<UnsafePointer<CChar>>?
```

## Parameters

- `image`: The library or framework you are inquiring about.
- `outCount`: The number of class names in the returned array.

## Return Value

An array of C strings representing all of the class names within the specified library or framework.

## See Also

### Working with Libraries

- [`objc_copyImageNames(_:)`](objc_copyimagenames(__)~87550c.md) — Returns the names of all the loaded Objective-C frameworks and dynamic libraries.
- [`class_getImageName(_:)`](class_getimagename(__)~cdccdd.md) — Returns the name of the dynamic library a class originated from.
