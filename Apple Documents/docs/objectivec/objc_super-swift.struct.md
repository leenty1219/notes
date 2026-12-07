---
title: "objc_super"
path: /documentation/objectivec/objc_super-swift.struct
url: https://developer.apple.com/documentation/objectivec/objc_super-swift.struct
kind: struct
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# objc_super

*Structure*

Specifies the superclass of an instance.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct objc_super
```

## Discussion

The compiler generates an `objc_super` data structure when it encounters the `super` keyword as the receiver of a message. It specifies the class definition of the particular superclass that should be messaged.

## Topics

### Fields

- [`receiver`](objc_super-swift.struct/receiver.md) — A pointer of type [`objc_object`](objc_object.md). Specifies an instance of a class.
- [`super_class`](objc_super-swift.struct/super_class.md) — A pointer to a [`Class`](class.md) data structure. Specifies the particular superclass of the instance to message.

### Instance Properties

- [`receiver`](objc_super-swift.struct/receiver.md) — A pointer of type [`objc_object`](objc_object.md). Specifies an instance of a class.
- [`super_class`](objc_super-swift.struct/super_class.md) — A pointer to a [`Class`](class.md) data structure. Specifies the particular superclass of the instance to message.

### Initializers

- [`init(receiver:super_class:)`](objc_super-swift.struct/init(receiver_super_class_)~01e7f1.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Instance Data Types

- [`objc_object`](objc_object.md) — Represents an instance of a class.
