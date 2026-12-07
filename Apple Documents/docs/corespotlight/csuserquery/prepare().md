---
title: "prepare()"
path: /documentation/corespotlight/csuserquery/prepare()
url: https://developer.apple.com/documentation/corespotlight/csuserquery/prepare()
kind: method
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# prepare()

*Type Method*

Performs one-time tasks that prepare Spotlight to search for content in all search indexes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
class func prepare()
```

## Mentioned in

- [Building a search interface for your app](../building-a-search-interface-for-your-app.md)

## Discussion

Call this method once during your app’s lifecycle to give Spotlight time to load the resources it needs for search. This preparation comes at a cost, so measure your app’s performance and determine an appropriate time to call it. For example, you might call it when you load an interface that includes search features.

You don’t need to call this method more than once during the lifetime of your app, but it’s safe to call the method multiple times.

## See Also

### Preparing to search

- [`prepareProtectionClasses(_:)`](prepareprotectionclasses(__)~85e9f3.md) — Performs one-time tasks that prepare Spotlight to search for content in one or more protected search indexes.
