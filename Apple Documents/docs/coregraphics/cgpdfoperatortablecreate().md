---
title: "CGPDFOperatorTableCreate()"
path: /documentation/coregraphics/cgpdfoperatortablecreate()
url: https://developer.apple.com/documentation/coregraphics/cgpdfoperatortablecreate()
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFOperatorTableCreate()

*Function*

Creates an empty PDF operator table.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFOperatorTableCreate() -> CGPDFOperatorTableRef?
```

## Return Value

An empty PDF operator table. In Objective-C, you’re responsible for releasing this object by calling [`CGPDFOperatorTableRelease(_:)`](cgpdfoperatortablerelease(__)~34d78f.md).

## Discussion

Call the function [`CGPDFOperatorTableSetCallback(_:_:_:)`](cgpdfoperatortablesetcallback(______)~de3bf5.md) to fill the operator table with callbacks.
