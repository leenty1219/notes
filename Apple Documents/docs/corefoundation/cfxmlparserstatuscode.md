---
title: "CFXMLParserStatusCode"
path: /documentation/corefoundation/cfxmlparserstatuscode
url: https://developer.apple.com/documentation/corefoundation/cfxmlparserstatuscode
kind: struct
module: Core Foundation
platforms: "macOS"
---

# CFXMLParserStatusCode

*Structure*

The various status and error flags that can be returned by the parser.

**Availability:** macOS

```swift
struct CFXMLParserStatusCode
```

## Overview

Parser status is determined by calling the [`CFXMLParserGetStatusCode`](cfxmlparsergetstatuscode.md) function. The parser reports errors to your application by invoking the [`CFXMLParserHandleErrorCallBack`](cfxmlparserhandleerrorcallback.md) function.

## Topics

### Constants

- [`statusParseNotBegun`](cfxmlparserstatuscode/statusparsenotbegun.md) — Indicates the parser has not begun.
- [`statusParseInProgress`](cfxmlparserstatuscode/statusparseinprogress.md) — Indicates the parser is in progress.
- [`errorUnexpectedEOF`](cfxmlparserstatuscode/errorunexpectedeof.md) — Indicates an unexpected EOF occurred.
- [`errorUnknownEncoding`](cfxmlparserstatuscode/errorunknownencoding.md) — Indicates an unknown encoding error.
- [`errorEncodingConversionFailure`](cfxmlparserstatuscode/errorencodingconversionfailure.md) — Indicates an encoding conversion error.
- [`errorMalformedProcessingInstruction`](cfxmlparserstatuscode/errormalformedprocessinginstruction.md) — Indicates a malformed processing instruction.
- [`errorMalformedDTD`](cfxmlparserstatuscode/errormalformeddtd.md) — Indicates a malformed DTD.
- [`errorMalformedName`](cfxmlparserstatuscode/errormalformedname.md) — Indicates a malformed name.
- [`errorMalformedCDSect`](cfxmlparserstatuscode/errormalformedcdsect.md) — Indicates a malformed CDATA section.
- [`errorMalformedCloseTag`](cfxmlparserstatuscode/errormalformedclosetag.md) — Indicates a malformed close tag.
- [`errorMalformedStartTag`](cfxmlparserstatuscode/errormalformedstarttag.md) — Indicates a malformed start tag.
- [`errorMalformedDocument`](cfxmlparserstatuscode/errormalformeddocument.md) — Indicates a malformed document.
- [`errorElementlessDocument`](cfxmlparserstatuscode/errorelementlessdocument.md) — Indicates a document containing no elements.
- [`errorMalformedComment`](cfxmlparserstatuscode/errormalformedcomment.md) — Indicates a malformed comment.
- [`errorMalformedCharacterReference`](cfxmlparserstatuscode/errormalformedcharacterreference.md) — Indicates a malformed character reference.
- [`errorMalformedParsedCharacterData`](cfxmlparserstatuscode/errormalformedparsedcharacterdata.md) — Indicates malformed character data.
- [`errorNoData`](cfxmlparserstatuscode/errornodata.md) — Indicates a no data error.

### Initializers

- [`init(rawValue:)`](cfxmlparserstatuscode/init(rawvalue_)~856649.md)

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

- [`CFXMLParserOptions`](cfxmlparseroptions.md) — Options you can use to control the parser’s treatment of an XML document.
