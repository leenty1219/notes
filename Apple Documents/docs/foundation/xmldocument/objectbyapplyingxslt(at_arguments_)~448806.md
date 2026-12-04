---
title: "objectByApplyingXSLT(at:arguments:)"
path: /documentation/foundation/xmldocument/objectbyapplyingxslt(at:arguments:)
url: https://developer.apple.com/documentation/foundation/xmldocument/objectbyapplyingxslt(at:arguments:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# objectByApplyingXSLT(at:arguments:)

*Instance Method*

Applies the XSLT pattern rules and templates located at a specified URL to the receiver and returns a document object containing transformed XML markup or an [`NSData`](../nsdata.md) object containing plain text, RTF text, and so on.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func objectByApplyingXSLT(at xsltURL: URL, arguments argument: [String : String]?) throws -> Any
```

## Parameters

- `xsltURL`: An [`NSURL`](../nsurl.md) object specifying a valid URL.
- `argument`: A dictionary containing [`NSString`](../nsstring.md) key-value pairs that are passed as runtime parameters to the XSLT processor. Pass in `nil` if you have no parameters to pass.

  > **Note**
>
>  Several XML websites discuss XSLT parameters, including O’Reilly Media’s [http://www.xml.com](http://www.xml.com).

## Return Value

Depending on intended output, the returns an `NSXMLDocument` object *or* an [`NSData`](../nsdata.md) data containing transformed XML or HTML markup. If the message is supposed to create plain text or RTF, then an `NSData` object is returned, otherwise an XML document object. The method returns  `nil` if XSLT processing did not succeed.

## Discussion

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Transforming a Document Using XSLT

- [`object(byApplyingXSLT:arguments:)`](object(byapplyingxslt_arguments_)~2bfce3.md) — Applies the XSLT pattern rules and templates (specified as a data object) to the receiver and returns a document object containing transformed XML or HTML markup.
- [`object(byApplyingXSLTString:arguments:)`](object(byapplyingxsltstring_arguments_)~46c392.md) — Applies the XSLT pattern rules and templates (specified as a string) to the receiver and returns a document object containing transformed XML or HTML markup.
