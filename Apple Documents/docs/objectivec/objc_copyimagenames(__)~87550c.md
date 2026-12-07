---
title: "objc_copyImageNames(_:)"
path: /documentation/objectivec/objc_copyimagenames(_:)
url: https://developer.apple.com/documentation/objectivec/objc_copyimagenames(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_copyImageNames(_:)

*Function*

Returns the names of all the loaded Objective-C frameworks and dynamic libraries.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_copyImageNames(_ outCount: UnsafeMutablePointer<UInt32>?) -> UnsafeMutablePointer<UnsafePointer<CChar>>
```

## Parameters

- `outCount`: The number of names in the returned array.

## Return Value

An array of C strings representing the names of all the loaded Objective-C frameworks and dynamic libraries.

## See Also

### Working with Libraries

- [`class_getImageName(_:)`](class_getimagename(__)~cdccdd.md) — Returns the name of the dynamic library a class originated from.
- [`objc_copyClassNamesForImage(_:_:)`](objc_copyclassnamesforimage(____)~5113b5.md) — Returns the names of all the classes within a specified library or framework.
