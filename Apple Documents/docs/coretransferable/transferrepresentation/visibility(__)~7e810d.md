---
title: "visibility(_:)"
path: /documentation/coretransferable/transferrepresentation/visibility(_:)
url: https://developer.apple.com/documentation/coretransferable/transferrepresentation/visibility(_:)
kind: method
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# visibility(_:)

*Instance Method*

Specifies the kinds of apps and processes that can see an item in transit.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func visibility(_ visibility: TransferRepresentationVisibility) -> some TransferRepresentation<Self.Item>

```

## Parameters

- `visibility`: The visibility level.
