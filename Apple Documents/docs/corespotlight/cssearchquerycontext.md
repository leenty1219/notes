---
title: "CSSearchQueryContext"
path: /documentation/corespotlight/cssearchquerycontext
url: https://developer.apple.com/documentation/corespotlight/cssearchquerycontext
kind: class
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CSSearchQueryContext

*Class*

The behavior configuration to use for a search query.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class CSSearchQueryContext
```

## Mentioned in

- [Searching for information in your app](searching-for-information-in-your-app.md)

## Topics

### Configuring search behavior

- [`fetchAttributes`](cssearchquerycontext/fetchattributes.md) — The attributes the system fetches for the searchable items.
- [`keyboardLanguage`](cssearchquerycontext/keyboardlanguage.md) — The language used for the query.
- [`sourceOptions`](cssearchquerycontext/sourceoptions-swift.property.md) — The query source options to allow or deny Mail messages in the search.
- [`CSSearchQueryContext.SourceOptions`](cssearchquerycontext/sourceoptions-swift.struct.md) — The query source options to allow or deny Mail messages in the search.

### Filtering the results

- [`filterQueries`](cssearchquerycontext/filterqueries.md) — The query string used to filter the results.

### Initializers

- [`init(coder:)`](cssearchquerycontext/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CSUserQueryContext`](csuserquerycontext.md) — The configuration details to apply to a user query.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Queries

- [Building a search interface for your app](building-a-search-interface-for-your-app.md) — Add a search interface to your app to execute Spotlight queries and offer suggested text completions.
- [Searching for information in your app](searching-for-information-in-your-app.md) — Search for app-specific content and refine search results using predicates and filters.
- [`CSUserQuery`](csuserquery.md) — A type you use to initiate searches from your interface and offer suggested text completions.
- [`CSUserQueryContext`](csuserquerycontext.md) — The configuration details to apply to a user query.
- [`CSSearchQuery`](cssearchquery.md) — A type you use to programmatically search the indexed app content.
- [`CSSuggestion`](cssuggestion.md) — The kind of suggestion to use in a query.
