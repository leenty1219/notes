---
title: "evaluate()"
path: /documentation/foundation/nspositionalspecifier/evaluate()
url: https://developer.apple.com/documentation/foundation/nspositionalspecifier/evaluate()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# evaluate()

*Instance Method*

Causes the receiver to evaluate its position.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func evaluate()
```

## Discussion

Calling [`insertionContainer`](insertioncontainer.md), [`insertionKey`](insertionkey.md), [`insertionIndex`](insertionindex.md), or [`insertionReplaces`](insertionreplaces.md) also causes the receiver to be evaluated, if it hasn’t already been evaluated.
