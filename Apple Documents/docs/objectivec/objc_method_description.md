---
title: "objc_method_description"
path: /documentation/objectivec/objc_method_description
url: https://developer.apple.com/documentation/objectivec/objc_method_description
kind: struct
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# objc_method_description

*Structure*

Defines an Objective-C method.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct objc_method_description
```

## Topics

### Fields

- [`name`](objc_method_description/name.md) — The name of the method at runtime.
- [`types`](objc_method_description/types.md) — The types of the method arguments.

### Initializers

- [`init()`](objc_method_description/init().md)
- [`init(name:types:)`](objc_method_description/init(name_types_)~8980eb.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Class-Definition Data Structures

- [`Method`](method.md) — An opaque type that represents a method in a class definition.
- [`Ivar`](ivar.md) — An opaque type that represents an instance variable.
- [`Category`](category.md) — An opaque type that represents a category.
- [`objc_property_t`](objc_property_t.md) — An opaque type that represents an Objective-C declared property.
- [`IMP`](imp.md) — A pointer to the start of a method implementation.
- [objc_cache](objc_cache.md) — Performance optimization for method calls. Contains pointers to recently used methods.
- [`objc_property_attribute_t`](objc_property_attribute_t.md) — Defines a property attribute.
