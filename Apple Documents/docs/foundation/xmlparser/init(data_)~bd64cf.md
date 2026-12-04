---
title: "init(data:)"
path: /documentation/foundation/xmlparser/init(data:)
url: https://developer.apple.com/documentation/foundation/xmlparser/init(data:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(data:)

*Initializer*

Initializes a parser with the XML contents encapsulated in a given data object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(data: Data)
```

## Parameters

- `data`: An [`NSData`](../nsdata.md) object containing XML markup.

## Return Value

An initialized `NSXMLParser` object or `nil` if an error occurs.

## Discussion

This method is the designated initializer.

## See Also

### Initializing a Parser Object

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Initializes a parser with the XML content referenced by the given URL.
- [`init(stream:)`](init(stream_)~5ca7fa.md) — Initializes a parser with the XML contents from the specified stream and parses it.
