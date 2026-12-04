---
title: "SortDescriptor"
path: /documentation/foundation/sortdescriptor
url: https://developer.apple.com/documentation/foundation/sortdescriptor
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# SortDescriptor

*Structure*

A serializable description of how to sort numerics and strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct SortDescriptor<Compared>
```

## Topics

### Creating Sort Descriptors

- [`init(_:comparing:)`](sortdescriptor/init(__comparing_)~71163c.md) — Creates a sort descriptor using a sort descriptor and a type that you specify.

### Using Sort Descriptors

- [`compare(_:_:)`](sortdescriptor/compare(____)~303eb4.md) — Provides the relative ordering of two elements.

### Inspecting Sort Descriptors

- [`order`](sortdescriptor/order.md) — The sort order that the sort descriptor uses to compare.

### Initializers

- [`init(_:comparator:)`](sortdescriptor/init(__comparator_)-16bsg~d26f6a.md)
- [`init(_:comparator:)`](sortdescriptor/init(__comparator_)-1xorc~121aee.md)
- [`init(_:comparator:)`](sortdescriptor/init(__comparator_)-7vg3x~863e89.md)
- [`init(_:comparator:)`](sortdescriptor/init(__comparator_)-9m8l9~646ded.md)
- [`init(_:comparator:order:)`](sortdescriptor/init(__comparator_order_)-2ouai~46ae57.md)
- [`init(_:comparator:order:)`](sortdescriptor/init(__comparator_order_)-4qaip~fbe94c.md)
- [`init(_:comparator:order:)`](sortdescriptor/init(__comparator_order_)-76h8b~e1a33f.md)
- [`init(_:comparator:order:)`](sortdescriptor/init(__comparator_order_)-pz7l~3e18b4.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-1t1a5~5a4fa5.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-29e6k~fa6700.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-29pto~d6d63f.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-2u61k~280e36.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-3fgjr~e45ccc.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-3iwfh~621042.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-3wlt2~980b5a.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-3wozy~37b66f.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-49ozr~81ee30.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-4b7jd~76329f.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-4doe9~41c004.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-4uo4r~6f4bae.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-4z0c9~878458.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-51msp~872ff8.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-52see~91de54.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-5lbot~aae66a.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-5myfn~1fc422.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-5s8d4~7ba408.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-5y1wt~bd19e2.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-7rdjb~ee885d.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-86gfd~14d851.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-8flg7~86ecde.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-8jc9k~29f526.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-8tm2c~f182bf.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-95o7r~777168.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-9noh7~95595f.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-9xg3w~b8168f.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-ks7r~2606eb.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-kwgp~97e801.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-qlnj~517202.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-rnot~666c90.md)
- [`init(_:order:)`](sortdescriptor/init(__order_)-z7th~9bb815.md)

### Instance Properties

- [`keyPath`](sortdescriptor/keypath.md) — The key path to the field for comparison.
- [`stringComparator`](sortdescriptor/stringcomparator.md) — A `String.StandardComparator` value.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SortComparator`](sortcomparator.md) — A comparison algorithm for a specified type.

## See Also

### Sorting

- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`ComparisonResult`](comparisonresult.md) — Constants that indicate sort order.
- [`SortComparator`](sortcomparator.md) — A comparison algorithm for a specified type.
- [`ComparableComparator`](comparablecomparator.md) — A comparator that compares types according to their conformance to the comparable protocol.
- [`KeyPathComparator`](keypathcomparator.md) — A comparator that uses another sort comparator to provide the comparison of values at a key path.
- [`SortOrder`](sortorder.md) — The orderings that you can perform sorts with.
