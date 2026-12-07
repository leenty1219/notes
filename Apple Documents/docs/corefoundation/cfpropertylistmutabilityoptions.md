---
title: "CFPropertyListMutabilityOptions"
path: /documentation/corefoundation/cfpropertylistmutabilityoptions
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistmutabilityoptions
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPropertyListMutabilityOptions

*Structure*

Type for flags that determine the degree of mutability of newly created property lists.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFPropertyListMutabilityOptions
```

## Overview

See [Property List Mutability Options](property_list_mutability_options.md) for possible values.

## Topics

### Initializers

- [`init(rawValue:)`](cfpropertylistmutabilityoptions/init(rawvalue_)~856649.md)

### Type Properties

- [`mutableContainers`](cfpropertylistmutabilityoptions/mutablecontainers.md) — Specifies that the property list should have mutable containers but immutable leaves.
- [`mutableContainersAndLeaves`](cfpropertylistmutabilityoptions/mutablecontainersandleaves.md) — Specifies that the property list should have mutable containers and mutable leaves.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
