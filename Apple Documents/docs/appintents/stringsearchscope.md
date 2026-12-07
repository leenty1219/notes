---
title: "StringSearchScope"
path: /documentation/appintents/stringsearchscope
url: https://developer.apple.com/documentation/appintents/stringsearchscope
kind: enum
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# StringSearchScope

*Enumeration*

Constants that describe the types of content your app includes in search results when the search criteria is a string.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
enum StringSearchScope
```

## Overview

When the search criteria is [`StringSearchCriteria`](stringsearchcriteria.md), use this type to specify the types of content your app searches. For most types of content, use the [`StringSearchScope.general`](stringsearchscope/general.md) option, which covers a broad range of content. If your app also searches media types, specify one or more of the other options.

## Topics

### Getting the search scopes

- [`StringSearchScope.freeformVideo`](stringsearchscope/freeformvideo.md) — The app supports searching for free-form video content like videos people upload to social media platforms.
- [`StringSearchScope.general`](stringsearchscope/general.md) — The app offers a general search functionality that’s exposed to the system.
- [`StringSearchScope.movies`](stringsearchscope/movies.md) — The app supports searching for structured movie content.
- [`StringSearchScope.tv`](stringsearchscope/tv.md) — The app supports searching for structured TV content including shows, seasons, or episodes.

### Getting the related types

- [`StringSearchScope.Specification`](stringsearchscope/specification.md)
- [`StringSearchScope.UnwrappedType`](stringsearchscope/unwrappedtype.md)
- [`StringSearchScope.ValueType`](stringsearchscope/valuetype.md)

## Relationships

### Conforms To

- [`AppEnum`](appenum.md) — An interface to express that a custom type has a predefined, static set of values.
- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Search

- [`ShowInAppSearchResultsIntent`](showinappsearchresultsintent.md) — An app intent that displays a set of search results in the app’s interface.
- [`StringSearchCriteria`](stringsearchcriteria.md) — A type that tells your app to match its items against a provided string.
