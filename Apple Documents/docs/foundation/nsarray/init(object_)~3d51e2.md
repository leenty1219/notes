---
title: "init(object:)"
path: /documentation/foundation/nsarray/init(object:)
url: https://developer.apple.com/documentation/foundation/nsarray/init(object:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(object:)

*Initializer*

Creates and returns an array containing a given object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(object anObject: Any)
```

## Parameters

- `anObject`: An object.

## Return Value

An array containing the single element `anObject`.

## Discussion

Alternatively, you can use array literal syntax in Objective-C or Swift to create an array containing a given object:

**Swift**

```swift
let array: NSArray = ["Hello, world!"]
```

**Objective-C**

```objc
NSArray *array = @[@"Hello, world!"];
```

## See Also

### Creating an Array

- [`init(objects:count:)`](init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.
