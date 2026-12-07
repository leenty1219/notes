---
title: "CGPDFOperatorTableSetCallback(_:_:_:)"
path: /documentation/coregraphics/cgpdfoperatortablesetcallback(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfoperatortablesetcallback(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFOperatorTableSetCallback(_:_:_:)

*Function*

Sets a callback function for a PDF operator.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFOperatorTableSetCallback(_ table: CGPDFOperatorTableRef, _ name: UnsafePointer<CChar>, _ callback: CGPDFOperatorCallback)
```

## Parameters

- `table`: A PDF operator table.
- `name`: The name of the PDF operator you want to set a callback for.
- `callback`: The callback to invoke for the PDF operator specified by the `name` parameter.

## Discussion

You call the function [`CGPDFOperatorTableSetCallback(_:_:_:)`](cgpdfoperatortablesetcallback(______)~de3bf5.md) for each PDF operator for which you want to provide a callback. See Appendix A in the *PDF Reference, Second Edition*, version 1.3, Adobe Systems Incorporated for a summary of PDF operators.
