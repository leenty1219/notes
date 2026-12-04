---
title: "ConfirmationConditions"
path: /documentation/appintents/confirmationconditions
url: https://developer.apple.com/documentation/appintents/confirmationconditions
kind: struct
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# ConfirmationConditions

*Structure*

Conditions for a confirmation request.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct ConfirmationConditions
```

## Overview

If any of the conditions are met, confirmation will be requested.

## Topics

### Type Properties

- [`lowConfidenceSource`](confirmationconditions/lowconfidencesource.md) — Only confirm if initiated from a low-confidence action source.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Disambiguation

- [`IntentChoiceOption`](intentchoiceoption.md) — A structure representing an entry in a list of options for a person to choose from before an app intent resumes its action.
