---
title: "StringSearchCriteria"
path: /documentation/appintents/stringsearchcriteria
url: https://developer.apple.com/documentation/appintents/stringsearchcriteria
kind: struct
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# StringSearchCriteria

*Structure*

A type that tells your app to match its items against a provided string.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
struct StringSearchCriteria
```

## Overview

Use this type in app intents that match your app’s content against a string-based value. When you define an app intent using the [`search`](appschema/systemintent/search.md) schema or the [`ShowInAppSearchResultsIntent`](showinappsearchresultsintent.md) protocol, apply this type to the [`criteria`](showinappsearchresultsintent/criteria-swift.property.md) property. When your app intent runs, the system sets that property to an instance of this structure and fills it with the search term. When you use this type in your app intent, use the accompanying [`StringSearchScope`](stringsearchscope.md) type for the [`searchScopes`](showinappsearchresultsintent/searchscopes.md) property.

## Topics

### Creating the search criteria

- [`init(term:)`](stringsearchcriteria/init(term_)~b40539.md) — Initializes the type with the specified search term.

### Getting the search term

- [`term`](stringsearchcriteria/term.md) — The string to use when matching items in your app.

### Getting related types

- [`defaultResolverSpecification`](stringsearchcriteria/defaultresolverspecification.md)
- [`StringSearchCriteria.Specification`](stringsearchcriteria/specification.md)
- [`StringSearchCriteria.UnwrappedType`](stringsearchcriteria/unwrappedtype.md)
- [`StringSearchCriteria.ValueType`](stringsearchcriteria/valuetype.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`IntentValueConvertible`](intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`SearchCriteria`](searchcriteria.md) — An interface for defining the criteria to use when searching your app’s content.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Search

- [`ShowInAppSearchResultsIntent`](showinappsearchresultsintent.md) — An app intent that displays a set of search results in the app’s interface.
- [`StringSearchScope`](stringsearchscope.md) — Constants that describe the types of content your app includes in search results when the search criteria is a string.
