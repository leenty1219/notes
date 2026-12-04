---
title: "objc_disposeClassPair(_:)"
path: /documentation/objectivec/objc_disposeclasspair(_:)
url: https://developer.apple.com/documentation/objectivec/objc_disposeclasspair(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_disposeClassPair(_:)

*Function*

Destroys a class and its associated metaclass.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_disposeClassPair(_ cls: AnyClass)
```

## Parameters

- `cls`: The class to be destroyed. This class must have been allocated using [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md).

## Discussion

Do not call this function if instances of the `cls` class or any subclass exist.

## See Also

### Adding Classes

- [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md) — Creates a new class and metaclass.
- [`objc_registerClassPair(_:)`](objc_registerclasspair(__)~2b3439.md) — Registers a class that was allocated using [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md).
- [`objc_duplicateClass(_:_:_:)`](objc_duplicateclass(______)~6564b1.md) — Used by Foundation’s Key-Value Observing.
