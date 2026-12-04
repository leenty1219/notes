---
title: "run()"
path: /documentation/foundation/nsspellserver/run()
url: https://developer.apple.com/documentation/foundation/nsspellserver/run()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# run()

*Instance Method*

Causes the receiver to start listening for spell-checking requests.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func run()
```

## Discussion

This method starts a loop that never returns; you need to set the `NSSpellServer` object’s delegate before sending this message.

## See Also

### Related Documentation

- [`delegate`](delegate.md) — Returns the receiver’s delegate.

### Providing Spelling Services

- [`registerLanguage(_:byVendor:)`](registerlanguage(__byvendor_)~ef7979.md) — Notifies the receiver of a language your spelling checker can check.
