---
title: "CGPDFOperatorTableRetain(_:)"
path: /documentation/coregraphics/cgpdfoperatortableretain(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfoperatortableretain(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFOperatorTableRetain(_:)

*Function*

Increments the retain count of a CGPDFOperatorTable object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFOperatorTableRetain(_ table: CGPDFOperatorTableRef) -> CGPDFOperatorTableRef
```

## Parameters

- `table`: A PDF operator table.

## Return Value

The same PDF operator table you passed in as the `table` parameter.

## See Also

### Retaining and Releasing a PDF Operator Table

- [`CGPDFOperatorTableRelease(_:)`](cgpdfoperatortablerelease(__)~34d78f.md) — Decrements the retain count of a CGPDFOperatorTable object.
