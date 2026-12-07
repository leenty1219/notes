---
title: "HKCategoryValueMenopausalState"
path: /documentation/healthkit/hkcategoryvaluemenopausalstate
url: https://developer.apple.com/documentation/healthkit/hkcategoryvaluemenopausalstate
kind: enum
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# HKCategoryValueMenopausalState

*Enumeration*

A value that indicates the menopausal state at a recorded point in time.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum HKCategoryValueMenopausalState
```

## Mentioned in

- [Recording and querying menopausal state](recording-and-querying-menopausal-state.md)

## Overview

Use these values when creating [`HKCategorySample`](hkcategorysample.md) instances with the [`menopausalState`](hkcategorytypeidentifier/menopausalstate.md) type. Each value records a person’s menopausal state at a specific date. Apps can query multiple samples over time to derive higher-level interpretations such as active periods, transitions, or current state.

## Topics

### Specifying a menopausal state value

- [`HKCategoryValueMenopausalState.menopause`](hkcategoryvaluemenopausalstate/menopause.md) — A value that indicates the person is in menopause at the sample date.
- [`HKCategoryValueMenopausalState.perimenopause`](hkcategoryvaluemenopausalstate/perimenopause.md) — A value that indicates the person is in perimenopause at the sample date.
- [`HKCategoryValueMenopausalState.none`](hkcategoryvaluemenopausalstate/none.md) — A value that indicates no menopausal state applies at the sample date.

### Creating a value

- [`init(rawValue:)`](hkcategoryvaluemenopausalstate/init(rawvalue_)~856649.md) — Initializes information about menopausal state.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HKCategoryValuePredicateProviding`](hkcategoryvaluepredicateproviding.md) — A protocol for objects that produce predicates that match category value samples.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Menopause

- [Recording and querying menopausal state](recording-and-querying-menopausal-state.md) — Personalize someone’s experience on a health app by tracking the information they record on menopausal state.
- [`menopausalState`](hkcategorytypeidentifier/menopausalstate.md) — An identifier for samples that record a person’s menopausal state.
- [`bleedingAfterMenopause`](hkcategorytypeidentifier/bleedingaftermenopause.md) — An identifier for samples that record bleeding after menopause.
