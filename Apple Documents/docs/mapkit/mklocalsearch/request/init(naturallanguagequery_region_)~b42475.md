---
title: "init(naturalLanguageQuery:region:)"
path: /documentation/mapkit/mklocalsearch/request/init(naturallanguagequery:region:)
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/request/init(naturallanguagequery:region:)
kind: init
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(naturalLanguageQuery:region:)

*Initializer*

Initializes and returns a local search request based on the provided string and region.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(naturalLanguageQuery: String, region: MKCoordinateRegion)
```

## Parameters

- `naturalLanguageQuery`: A string containing the desired search item.
- `region`: A map region that provides a hint as to where to search.

## See Also

### Initializing a natural language search request

- [`init(naturalLanguageQuery:)`](init(naturallanguagequery_)~07e212.md) — Initializes and returns a local search request based on the provided string.
