---
title: "AppSchema.SystemIntent"
path: /documentation/appintents/appschema/systemintent
url: https://developer.apple.com/documentation/appintents/appschema/systemintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.SystemIntent

*Protocol*

Identifies intent schemas in the system domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol SystemIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`open`](systemintent/open.md) — An intent schema that opens an item in the application.
- [`search`](systemintent/search.md) — An intent schema that navigates to search results. *(deprecated)*
- [`searchInApp`](systemintent/searchinapp.md) — An intent schema that navigates to search results.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`open`](systemintent/open.md) — An intent schema that opens an item in the application.
- [`searchInApp`](systemintent/searchinapp.md) — An intent schema that navigates to search results.
