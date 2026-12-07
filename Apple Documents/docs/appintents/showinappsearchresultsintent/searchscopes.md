---
title: "searchScopes"
path: /documentation/appintents/showinappsearchresultsintent/searchscopes
url: https://developer.apple.com/documentation/appintents/showinappsearchresultsintent/searchscopes
kind: property
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# searchScopes

*Type Property*

The scope of the search in your app’s content.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
static var searchScopes: Self.Criteria.SearchScopes { get }
```

## Discussion

Use this property to indicate the portions of your content the type searches. The type of this property depends on the search criteria you use. For example, if your app intent supports [`StringSearchCriteria`](../stringsearchcriteria.md), the value of this type is an array of [`StringSearchScope`](../stringsearchscope.md) values.

## Default Implementations

### ShowInAppSearchResultsIntent Implementations

- [`searchScopes`](searchscopes-5p2sw.md) — A default value that helps the system understand the scope of an app intent that shows the results of a string-based search.
- [`searchScopes`](searchscopes-7ve8b.md)
