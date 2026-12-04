---
title: "heading"
path: /documentation/corelocation/cllocationmanager/heading
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/heading
kind: property
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# heading

*Instance Property*

The most recently reported heading.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
@NSCopying var heading: CLHeading? { get }
```

## Discussion

The value of this property is `nil` if heading updates have never been initiated.

## See Also

### Getting recent location and heading data

- [`location`](location.md) — The most recently retrieved user location.
