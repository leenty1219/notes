---
title: "shareMetadata(for:)"
path: /documentation/cloudkit/ckcontainer/sharemetadata(for:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/sharemetadata(for:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# shareMetadata(for:)

*Instance Method*

Fetches the share metadata for the specified share URL.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func shareMetadata(for url: URL) async throws -> CKShare.Metadata
```

## Parameters

- `url`: The share URL that CloudKit uses to locate the metadata.

## Return Value

The share metadata for the share URL.
