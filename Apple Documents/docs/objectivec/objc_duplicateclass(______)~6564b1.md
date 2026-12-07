---
title: "objc_duplicateClass(_:_:_:)"
path: /documentation/objectivec/objc_duplicateclass(_:_:_:)
url: https://developer.apple.com/documentation/objectivec/objc_duplicateclass(_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_duplicateClass(_:_:_:)

*Function*

Used by Foundation’s Key-Value Observing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_duplicateClass(_ original: AnyClass, _ name: UnsafePointer<CChar>, _ extraBytes: Int) -> AnyClass
```

## Discussion

Do not call this function yourself.

## See Also

### Adding Classes

- [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md) — Creates a new class and metaclass.
- [`objc_disposeClassPair(_:)`](objc_disposeclasspair(__)~40c5c0.md) — Destroys a class and its associated metaclass.
- [`objc_registerClassPair(_:)`](objc_registerclasspair(__)~2b3439.md) — Registers a class that was allocated using [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md).
