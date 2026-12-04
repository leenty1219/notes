---
title: "NSKeyValueOperator"
path: /documentation/foundation/nskeyvalueoperator
url: https://developer.apple.com/documentation/foundation/nskeyvalueoperator
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyValueOperator

*Structure*

These constants define the available array operators. See [Using Collection Operators](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/CollectionOperators.html) for more information.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSKeyValueOperator
```

## Topics

### Type Properties

- [`averageKeyValueOperator`](nskeyvalueoperator/averagekeyvalueoperator.md) — The @avg array operator.
- [`countKeyValueOperator`](nskeyvalueoperator/countkeyvalueoperator.md) — The @count array operator.
- [`distinctUnionOfArraysKeyValueOperator`](nskeyvalueoperator/distinctunionofarrayskeyvalueoperator.md) — The @distinctUnionOfArrays array operator.
- [`distinctUnionOfObjectsKeyValueOperator`](nskeyvalueoperator/distinctunionofobjectskeyvalueoperator.md) — The @distinctUnionOfObjects array operator.
- [`distinctUnionOfSetsKeyValueOperator`](nskeyvalueoperator/distinctunionofsetskeyvalueoperator.md) — The @distinctUnionOfSets array operator.
- [`maximumKeyValueOperator`](nskeyvalueoperator/maximumkeyvalueoperator.md) — The @max array operator.
- [`minimumKeyValueOperator`](nskeyvalueoperator/minimumkeyvalueoperator.md) — The @min array operator.
- [`sumKeyValueOperator`](nskeyvalueoperator/sumkeyvalueoperator.md) — The @sum array operator.
- [`unionOfArraysKeyValueOperator`](nskeyvalueoperator/unionofarrayskeyvalueoperator.md) — The @unionOfArrays array operator.
- [`unionOfObjectsKeyValueOperator`](nskeyvalueoperator/unionofobjectskeyvalueoperator.md) — The @unionOfObjects array operator.
- [`unionOfSetsKeyValueOperator`](nskeyvalueoperator/unionofsetskeyvalueoperator.md) — The @unionOfSets array operator.

### Initializers

- [`init(rawValue:)`](nskeyvalueoperator/init(rawvalue_)~856649.md)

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
- [`NSKeyValueChangeKey`](nskeyvaluechangekey.md) — The keys that can appear in the change dictionary.
- [`NSKeyValueObservedChange`](nskeyvalueobservedchange.md)
- [`PresentationIntent`](presentationintent.md) — A type that defines presentation intent for blocks of characters like paragraphs, lists, block quotes, and tables.
