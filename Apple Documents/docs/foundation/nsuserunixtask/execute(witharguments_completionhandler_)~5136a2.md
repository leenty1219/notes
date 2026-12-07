---
title: "execute(withArguments:completionHandler:)"
path: /documentation/foundation/nsuserunixtask/execute(witharguments:completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsuserunixtask/execute(witharguments:completionhandler:)
kind: method
module: Foundation
platforms: "macOS 10.8+"
---

# execute(withArguments:completionHandler:)

*Instance Method*

Execute the unix script with the specified arguments.

**Availability:** macOS 10.8+

```swift
func execute(withArguments arguments: [String]?, completionHandler handler: NSUserUnixTask.CompletionHandler? = nil)
```
*Platforms: macOS*

```swift
func execute(withArguments arguments: [String]?) async throws
```
*Platforms: macOS*

## Parameters

- `arguments`: An array of `NSString` objects containing the script arguments. The arguments do not undergo shell expansion, so you do not need to do special quoting, and shell variables are not resolved.
- `handler`: The completion handler Block that returns the result. See [`NSUserUnixTask.CompletionHandler`](completionhandler.md).

## Discussion

This method should be invoked no more than once for a given instance of the class.

If the script completed normally, the completion handler’s `error` parameter will be `nil`.

## See Also

### Related Documentation

- [`standardOutput`](standardoutput.md) — The standard output stream.
- [`standardError`](standarderror.md) — The standard error stream.
- [`init(url:)`](../nsuserscripttask/init(url_)-2qgls~e8bb11.md) — Return a user script task instance given a URL for a script file.
- [`standardInput`](standardinput.md) — The standard input stream.
