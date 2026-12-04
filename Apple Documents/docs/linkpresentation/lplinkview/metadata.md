---
title: "metadata"
path: /documentation/linkpresentation/lplinkview/metadata
url: https://developer.apple.com/documentation/linkpresentation/lplinkview/metadata
kind: property
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# metadata

*Instance Property*

The metadata from which to generate a rich presentation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
@NSCopying var metadata: LPLinkMetadata { get set }
```

## Discussion

This can either be generated automatically from a URL by LPMetadataProvider, or manually constructed with the desired data.
