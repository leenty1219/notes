---
title: "xmlData(options:)"
path: /documentation/foundation/xmldocument/xmldata(options:)
url: https://developer.apple.com/documentation/foundation/xmldocument/xmldata(options:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# xmlData(options:)

*Instance Method*

Returns the XML string representation of the receiver—that is, the entire document—encapsulated in a data object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func xmlData(options: XMLNode.Options = []) -> Data
```

## Parameters

- `options`: One or more options (bit-OR’d if multiple) to affect the output of the document; see Constants for the valid output options.

## Discussion

The encoding used is based on the value returned from [`characterEncoding`](characterencoding.md).

## See Also

### Writing a Document as XML Data

- [`xmlData`](xmldata.md) — Returns the XML string representation of the receiver—that is, the entire document—encapsulated in a data object.
