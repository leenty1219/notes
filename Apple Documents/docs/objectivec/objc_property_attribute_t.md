---
title: "objc_property_attribute_t"
path: /documentation/objectivec/objc_property_attribute_t
url: https://developer.apple.com/documentation/objectivec/objc_property_attribute_t
kind: struct
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# objc_property_attribute_t

*Structure*

Defines a property attribute.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct objc_property_attribute_t
```

## Topics

### Initializers

- [`init(name:value:)`](objc_property_attribute_t/init(name_value_)~cf420b.md)

### Instance Properties

- [`name`](objc_property_attribute_t/name.md) — The name of the attribute.
- [`value`](objc_property_attribute_t/value.md) — The value of the attribute (usually empty).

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
- [`objc_method_description`](objc_method_description.md) — Defines an Objective-C method.
- [objc_cache](objc_cache.md) — Performance optimization for method calls. Contains pointers to recently used methods.
