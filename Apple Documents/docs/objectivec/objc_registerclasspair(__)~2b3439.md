---
title: "objc_registerClassPair(_:)"
path: /documentation/objectivec/objc_registerclasspair(_:)
url: https://developer.apple.com/documentation/objectivec/objc_registerclasspair(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_registerClassPair(_:)

*Function*

Registers a class that was allocated using [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_registerClassPair(_ cls: AnyClass)
```

## Parameters

- `cls`: The class you want to register.

## See Also

### Adding Classes

- [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md) — Creates a new class and metaclass.
- [`objc_disposeClassPair(_:)`](objc_disposeclasspair(__)~40c5c0.md) — Destroys a class and its associated metaclass.
- [`objc_duplicateClass(_:_:_:)`](objc_duplicateclass(______)~6564b1.md) — Used by Foundation’s Key-Value Observing.
