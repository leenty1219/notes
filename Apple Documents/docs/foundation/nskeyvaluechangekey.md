---
title: "NSKeyValueChangeKey"
path: /documentation/foundation/nskeyvaluechangekey
url: https://developer.apple.com/documentation/foundation/nskeyvaluechangekey
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyValueChangeKey

*Structure*

The keys that can appear in the change dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSKeyValueChangeKey
```

## Discussion

These constants are used as keys in the change dictionary passed to [`observeValue(forKeyPath:of:change:context:)`](../objectivec/nsobject-swift.class/observevalue(forkeypath_of_change_context_)~7195e1.md).

## Topics

### Type Properties

- [`indexesKey`](nskeyvaluechangekey/indexeskey.md) — If the value of the [`kindKey`](nskeyvaluechangekey/kindkey.md) entry is [`NSKeyValueChange.insertion`](nskeyvaluechange/insertion.md), [`NSKeyValueChange.removal`](nskeyvaluechange/removal.md), or [`NSKeyValueChange.replacement`](nskeyv...
- [`kindKey`](nskeyvaluechangekey/kindkey.md) — An `NSNumber` object that contains a value corresponding to one of the [`NSKeyValueChange`](nskeyvaluechange.md) enums, indicating what sort of change has occurred.
- [`newKey`](nskeyvaluechangekey/newkey.md) — If the value of the [`kindKey`](nskeyvaluechangekey/kindkey.md) entry is [`NSKeyValueChange.setting`](nskeyvaluechange/setting.md), and [`new`](nskeyvalueobservingoptions/new.md) was specified when the observer was registered, the value ...
- [`notificationIsPriorKey`](nskeyvaluechangekey/notificationispriorkey.md) — If the [`prior`](nskeyvalueobservingoptions/prior.md) option was specified when the observer was registered this notification is sent prior to a change.
- [`oldKey`](nskeyvaluechangekey/oldkey.md) — If the value of the [`kindKey`](nskeyvaluechangekey/kindkey.md) entry is [`NSKeyValueChange.setting`](nskeyvaluechange/setting.md), and [`old`](nskeyvalueobservingoptions/old.md) was specified when the observer was registered, the value ...

### Initializers

- [`init(rawValue:)`](nskeyvaluechangekey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Structures

- [`AsyncCharacterSequence`](asynccharactersequence.md) — An asynchronous sequence of characters.
- [`AsyncLineSequence`](asynclinesequence.md) — An asynchronous sequence of lines of text.
- [`AsyncUnicodeScalarSequence`](asyncunicodescalarsequence.md) — An asychronous sequence of Unicode scalar values.
- [`Expression`](expression.md)
- [`NSAttributedStringFormattingContextKey`](nsattributedstringformattingcontextkey.md) — A type that represents a key in the formatting context dictionary.
- [`NSKeyValueObservedChange`](nskeyvalueobservedchange.md)
- [`NSKeyValueOperator`](nskeyvalueoperator.md) — These constants define the available array operators. See [Using Collection Operators](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/CollectionOperators.html) for more information.
- [`PresentationIntent`](presentationintent.md) — A type that defines presentation intent for blocks of characters like paragraphs, lists, block quotes, and tables.
