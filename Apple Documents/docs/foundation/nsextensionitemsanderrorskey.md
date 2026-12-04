---
title: "NSExtensionItemsAndErrorsKey"
path: /documentation/foundation/nsextensionitemsanderrorskey
url: https://developer.apple.com/documentation/foundation/nsextensionitemsanderrorskey
kind: var
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSExtensionItemsAndErrorsKey

*Global Variable*

The extension items and errors key.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSExtensionItemsAndErrorsKey: String
```

## Discussion

This key appears in the [`userInfo`](nserror/userinfo.md) dictionary of the [`NSError`](nserror.md) object that [`cancelRequest(withError:)`](nsextensioncontext/cancelrequest(witherror_)~7a9eaf.md) returns.

This key’s value is a dictionary of [`NSExtensionItem`](nsextensionitem.md) objects and associated [`NSError`](nserror.md) instances.

## See Also

### Handling requests

- [`completeRequest(returningItems:completionHandler:)`](nsextensioncontext/completerequest(returningitems_completionhandler_)~750654.md) — Tells the host app to complete the app extension request with an array of result items.
- [`cancelRequest(withError:)`](nsextensioncontext/cancelrequest(witherror_)~7a9eaf.md) — Tells the host app to cancel the app extension request, with a supplied error.
