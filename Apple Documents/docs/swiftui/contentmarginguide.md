---
title: "ContentMarginGuide"
path: /documentation/swiftui/contentmarginguide
url: https://developer.apple.com/documentation/swiftui/contentmarginguide
kind: struct
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+"
---

# ContentMarginGuide

*Structure*

A guide for resolving the content margins for a view.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+

```swift
struct ContentMarginGuide
```

## Overview

Apply a guide to a view with the [`contentMargins(for:edges:alignment:)`](view/contentmargins(for_edges_alignment_)~e91895.md) modifier, or read its value from a [`GeometryProxy`](geometryproxy.md). SwiftUI provides [`container`](contentmarginguide/container.md).

## Topics

### Type Properties

- [`container`](contentmarginguide/container.md) — The margins of the container the view is in.
