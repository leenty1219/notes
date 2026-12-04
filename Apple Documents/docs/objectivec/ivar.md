---
title: "Ivar"
path: /documentation/objectivec/ivar
url: https://developer.apple.com/documentation/objectivec/ivar
kind: typealias
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# Ivar

*Type Alias*

An opaque type that represents an instance variable.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias Ivar = OpaquePointer
```

## See Also

### Class-Definition Data Structures

- [`Method`](method.md) — An opaque type that represents a method in a class definition.
- [`Category`](category.md) — An opaque type that represents a category.
- [`objc_property_t`](objc_property_t.md) — An opaque type that represents an Objective-C declared property.
- [`IMP`](imp.md) — A pointer to the start of a method implementation.
- [`objc_method_description`](objc_method_description.md) — Defines an Objective-C method.
- [objc_cache](objc_cache.md) — Performance optimization for method calls. Contains pointers to recently used methods.
- [`objc_property_attribute_t`](objc_property_attribute_t.md) — Defines a property attribute.
