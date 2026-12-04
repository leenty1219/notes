---
title: "decodeMarkdown(from:)"
path: /documentation/foundation/markdowndecodableattributedstringkey/decodemarkdown(from:)
url: https://developer.apple.com/documentation/foundation/markdowndecodableattributedstringkey/decodemarkdown(from:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# decodeMarkdown(from:)

*Type Method*

Decodes a value from the provided decoder.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func decodeMarkdown(from decoder: any Decoder) throws -> Self.Value
```

## Parameters

- `decoder`: The decoder to read data from.

## Return Value

The decoded value.

## Discussion

This method throws an error if reading from the decoder fails, or if the data read is corrupted or otherwise invalid.

## Default Implementations

### MarkdownDecodableAttributedStringKey Implementations

- [`decodeMarkdown(from:)`](decodemarkdown(from_)-8vpq6~9ec350.md) — Decodes a value from the provided decoder, using a default implementation.
