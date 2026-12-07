---
title: "Property comparators"
path: /documentation/appintents/property-comparators
url: https://developer.apple.com/documentation/appintents/property-comparators
kind: collectionGroup
module: App Intents
---

# Property comparators

*API Collection*

Specify the type of comparison to perform during a property-matched query.

## Topics

### Equatable comparisons

- [`EqualToComparator`](equaltocomparator.md) — An object that determines whether the value of an equatable property is equal to the specified value.
- [`NotEqualToComparator`](notequaltocomparator.md) — An object that determines whether the value of an equatable property is not equal to the specified value.
- [`GreaterThanComparator`](greaterthancomparator.md) — An object that determines whether the value of a comparable property is greater than the specified value.
- [`GreaterThanOrEqualToComparator`](greaterthanorequaltocomparator.md) — An object that determines whether the value of a comparable property is greater than or equal to the specified value.
- [`LessThanComparator`](lessthancomparator.md) — An object that determines whether the value of a comparable property is less than the specified value.
- [`LessThanOrEqualToComparator`](lessthanorequaltocomparator.md) — An object that determines whether the value of a comparable property is less than or equal to the specified value.
- [`IsBetweenComparator`](isbetweencomparator.md) — This comparator is only supported for `Date` types in Shortcuts.

### String comparisons

- [`HasPrefixComparator`](hasprefixcomparator.md) — An object that determines whether the value of a string property has the specified prefix.
- [`HasSuffixComparator`](hassuffixcomparator.md) — An object that determines whether the value of a string property has the specified suffix.
- [`StringComparisonOperator`](stringcomparisonoperator.md)

### Containment comparisons

- [`ContainsComparator`](containscomparator.md) — An object that determines whether the value of sequence property contains the specified value.

## See Also

### Property declarations

- [`ComputedProperty()`](computedproperty().md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:)`](computedproperty(title_)~52aeee.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(indexingKey:)`](computedproperty(indexingkey_)~1d7e31.md) — A macro that adds a computed app entity property with get and set accessors.
- [`ComputedProperty(customIndexingKey:)`](computedproperty(customindexingkey_)~d71a71.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:customIndexingKey:)`](computedproperty(title_customindexingkey_)~2e9ce2.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:indexingKey:)`](computedproperty(title_indexingkey_)~85a1b3.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`DeferredProperty()`](deferredproperty().md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(title:)`](deferredproperty(title_)~4f5628.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(indexingKey:)`](deferredproperty(indexingkey_)~bb03d3.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(title:indexingKey:)`](deferredproperty(title_indexingkey_)~8d1e37.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`EntityProperty`](entityproperty.md) — A property wrapper that exposes the associated property to the system.
- [`EntityPropertyModifiers`](entitypropertymodifiers.md)
