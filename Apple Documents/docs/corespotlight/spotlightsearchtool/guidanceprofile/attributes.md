---
title: "attributes"
path: /documentation/corespotlight/spotlightsearchtool/guidanceprofile/attributes
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/guidanceprofile/attributes
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# attributes

*Instance Property*

The relevant attributes from your content that you want to search.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var attributes: [SearchableItemAttribute]?
```

## Discussion

Use this property to specify only the attributes that are relevant for your content. If you provide a value for this property, the search tool considers only the attributes you specify. If you don’t specify a value for this property, or set the value to `nil`, all attributes are available during searches.
