---
title: "sourceOptions"
path: /documentation/corespotlight/corespotlightsource/sourceoptions
url: https://developer.apple.com/documentation/corespotlight/corespotlightsource/sourceoptions
kind: property
module: CoreSpotlight
platforms: "macOS 27.0+"
---

# sourceOptions

*Instance Property*

Options you use to specify access to restricted content.

**Availability:** macOS 27.0+

```swift
var sourceOptions: CSSearchQueryContext.SourceOptions
```

## Discussion

Use this property to specify access to sensitive items like email.

## See Also

### Configuring the search options

- [`fetchAttributes`](fetchattributes.md) — The attributes to fetch for each item and provide to the model.
- [`maximumResultCount`](maximumresultcount.md) — The maximum number of results to retrieve from this source.
