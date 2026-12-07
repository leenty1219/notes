---
title: "objc_object"
path: /documentation/objectivec/objc_object
url: https://developer.apple.com/documentation/objectivec/objc_object
kind: struct
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# objc_object

*Structure*

Represents an instance of a class.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct objc_object
```

## Topics

### Initializers

- [`init(isa:)`](objc_object/init(isa_)~3d9e4c.md)

### Instance Properties

- [`isa`](objc_object/isa.md) — A pointer to the class definition of which this object is an instance. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Instance Data Types

- [`objc_super`](objc_super-swift.struct.md) — Specifies the superclass of an instance.
