---
title: "CFXMLParserOptions"
path: /documentation/corefoundation/cfxmlparseroptions
url: https://developer.apple.com/documentation/corefoundation/cfxmlparseroptions
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLParserOptions

*Structure*

Options you can use to control the parser’s treatment of an XML document.

**Availability:** macOS

```swift
struct CFXMLParserOptions
```

## Overview

These are the various options you use to configure the parser. An option flag of 0 ([`kCFXMLParserNoOptions`](cfxmlparseroptions/kcfxmlparsernooptions.md)) leaves the XML as “intact” as possible (reports all structures; performs no replacements). Hence, to make the parser do the most work, returning only the pure element tree, set the option flag to [`allOptions`](cfxmlparseroptions/alloptions.md).

## Topics

### Constants

- [`validateDocument`](cfxmlparseroptions/validatedocument.md) — Validates the document against its grammar from the DTD, reporting any errors. Currently not supported.
- [`skipMetaData`](cfxmlparseroptions/skipmetadata.md) — Silently skip over metadata constructs (the DTD and comments).
- [`replacePhysicalEntities`](cfxmlparseroptions/replacephysicalentities.md) — Replaces declared entities like `&lt`;. Note that other than the 5 predefined entities (`lt`, `gt`, `quot`, `amp`, `apos`), these must be defined in the DTD. Currently not supported.
- [`skipWhitespace`](cfxmlparseroptions/skipwhitespace.md)
- [`resolveExternalEntities`](cfxmlparseroptions/resolveexternalentities.md) — Resolves all external entities.
- [`addImpliedAttributes`](cfxmlparseroptions/addimpliedattributes.md) — Where the DTD specifies implied attribute-value pairs for a particular element, add those pairs to any occurrences of the element in the element tree. Currently not supported.
- [`allOptions`](cfxmlparseroptions/alloptions.md) — Makes the parser do the most work, returning only the pure elementtree.

### Initializers

- [`init(rawValue:)`](cfxmlparseroptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`CFXMLParserStatusCode`](cfxmlparserstatuscode.md) — The various status and error flags that can be returned by the parser.
