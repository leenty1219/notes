---
title: "coreSpotlightExporter"
path: /documentation/coredata/nspersistentstore/corespotlightexporter
url: https://developer.apple.com/documentation/coredata/nspersistentstore/corespotlightexporter
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# coreSpotlightExporter

*Instance Property*

The spotlight exporter associated with this persistent store.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
var coreSpotlightExporter: NSCoreDataCoreSpotlightDelegate { get }
```

## Discussion

Spotlight support isn’t available in a compatible iPad or iPhone app running in visionOS.
