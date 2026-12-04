---
title: "NSKeyValueObservingOptions"
path: /documentation/foundation/nskeyvalueobservingoptions
url: https://developer.apple.com/documentation/foundation/nskeyvalueobservingoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyValueObservingOptions

*Structure*

The values that can be returned in a change dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSKeyValueObservingOptions
```

## Overview

These constants are passed to [`addObserver(_:forKeyPath:options:context:)`](../objectivec/nsobject-swift.class/addobserver(__forkeypath_options_context_)~f8b213.md) and determine the values that are returned as part of the change dictionary passed to an [`observeValue(forKeyPath:of:change:context:)`](../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md). You can pass `0` if you require no change dictionary values.

## Topics

### Constants

- [`new`](nskeyvalueobservingoptions/new.md) — Indicates that the change dictionary should provide the new attribute value, if applicable.
- [`old`](nskeyvalueobservingoptions/old.md) — Indicates that the change dictionary should contain the old attribute value, if applicable.
- [`initial`](nskeyvalueobservingoptions/initial.md) — If specified, a notification should be sent to the observer immediately, before the observer registration method even returns.
- [`prior`](nskeyvalueobservingoptions/prior.md) — Whether separate notifications should be sent to the observer before and after each change, instead of a single notification after the change.

### Initializers

- [`init(rawValue:)`](nskeyvalueobservingoptions/init(rawvalue_)~856649.md)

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

## See Also

### Enumerations

- [`NSGrammaticalCase`](nsgrammaticalcase.md)
- [`NSGrammaticalDefiniteness`](nsgrammaticaldefiniteness.md)
- [`NSGrammaticalDetermination`](nsgrammaticaldetermination.md)
- [`NSGrammaticalPerson`](nsgrammaticalperson.md)
- [`NSGrammaticalPronounType`](nsgrammaticalpronountype.md)
- [`NSKeyValueChange`](nskeyvaluechange.md) — The kinds of changes that can be observed.
- [`NSKeyValueSetMutationKind`](nskeyvaluesetmutationkind.md)
