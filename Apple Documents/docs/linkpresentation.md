---
title: "Link Presentation"
path: /documentation/linkpresentation
url: https://developer.apple.com/documentation/linkpresentation
kind: module
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# Link Presentation

*Framework*

Fetch, provide, and present rich links in your app.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

## Overview

The Link Presentation framework enables you to present content-rich URLs in a consistent way. Retrieve metadata from a URL, present the rich link content inside your app, and provide link metadata to the share sheet experience in iOS.

![Diagram showing how an LPLinkView presents a map URL with an image of the map on top, and the name and address of the location underneath.](https://developer.apple.com/images/com.apple.Link-Presentation/linkpresentation-1@2x.png)

For more information about presenting links, see WWDC 2019 session [262: Embedding and Sharing Visually Rich Links](https://developer.apple.com/videos/play/wwdc2019/262/).

## Topics

### Link metadata

- [`LPMetadataProvider`](linkpresentation/lpmetadataprovider.md) — An object that retrieves metadata for a URL.
- [`LPLinkMetadata`](linkpresentation/lplinkmetadata.md) — An object that contains metadata about a URL.

### Rich links

- [`LPLinkView`](linkpresentation/lplinkview.md) — A rich visual representation of a link.

### Reference

- [LinkPresentation Errors](linkpresentation/errors.md)
- [LinkPresentation Macros](linkpresentation/macros.md)

### Structures

- [`LinkMetadata`](linkpresentation/linkmetadata.md) — A structure containing metadata about a URL.
