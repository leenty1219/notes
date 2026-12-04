---
title: "importedContentTypes()"
path: /documentation/coretransferable/transferable/importedcontenttypes()-swift.method
url: https://developer.apple.com/documentation/coretransferable/transferable/importedcontenttypes()-swift.method
kind: method
module: Core Transferable
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# importedContentTypes()

*Instance Method*

Content types supported by a given value’s `Transferable` conformance for import (like drop or paste).

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
func importedContentTypes() -> [UTType]
```

## Discussion

Returns a list of all content types available for import. The default implementation of this function is available to all types that conform to [`Transferable`](../transferable.md) protocol.
