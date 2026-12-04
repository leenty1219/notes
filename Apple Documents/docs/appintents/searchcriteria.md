---
title: "SearchCriteria"
path: /documentation/appintents/searchcriteria
url: https://developer.apple.com/documentation/appintents/searchcriteria
kind: protocol
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# SearchCriteria

*Protocol*

An interface for defining the criteria to use when searching your app’s content.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
protocol SearchCriteria : _IntentValue, Hashable, Sendable
```

## Overview

The system uses this protocol to define the search criteria it supports. Use only the system-defined types that adopt this protocol, and don’t adopt this protocol in your own types.

## Topics

### Associated Types

- [`SearchScopes`](searchcriteria/searchscopes.md)

## Relationships

### Inherits From

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`StringSearchCriteria`](stringsearchcriteria.md) — A type that tells your app to match its items against a provided string.

## See Also

### Providing the search criteria

- [`criteria`](showinappsearchresultsintent/criteria-swift.property.md) — The information to use when performing the search.
- [`Criteria`](showinappsearchresultsintent/criteria-swift.associatedtype.md)
