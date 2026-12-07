---
title: "NSKeyValueChange"
path: /documentation/foundation/nskeyvaluechange
url: https://developer.apple.com/documentation/foundation/nskeyvaluechange
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyValueChange

*Enumeration*

The kinds of changes that can be observed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum NSKeyValueChange
```

## Overview

These constants are returned as the value for a [`kindKey`](nskeyvaluechangekey/kindkey.md) key in the change dictionary passed to [`observeValue(forKeyPath:of:change:context:)`](../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md) indicating the type of change made.

## Topics

### Constants

- [`NSKeyValueChange.setting`](nskeyvaluechange/setting.md) — Indicates that the value of the observed key path was set to a new value. This change can occur when observing an attribute of an object, as well as properties that specify to-one and to-many relationships.
- [`NSKeyValueChange.insertion`](nskeyvaluechange/insertion.md) — Indicates that an object has been inserted into the to-many relationship that is being observed.
- [`NSKeyValueChange.removal`](nskeyvaluechange/removal.md) — Indicates that an object has been removed from the to-many relationship that is being observed.
- [`NSKeyValueChange.replacement`](nskeyvaluechange/replacement.md) — Indicates that an object has been replaced in the to-many relationship that is being observed.

### Initializers

- [`init(rawValue:)`](nskeyvaluechange/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`NSGrammaticalCase`](nsgrammaticalcase.md)
- [`NSGrammaticalDefiniteness`](nsgrammaticaldefiniteness.md)
- [`NSGrammaticalDetermination`](nsgrammaticaldetermination.md)
- [`NSGrammaticalPerson`](nsgrammaticalperson.md)
- [`NSGrammaticalPronounType`](nsgrammaticalpronountype.md)
- [`NSKeyValueObservingOptions`](nskeyvalueobservingoptions.md) — The values that can be returned in a change dictionary.
- [`NSKeyValueSetMutationKind`](nskeyvaluesetmutationkind.md)
