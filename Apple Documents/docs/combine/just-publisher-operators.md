---
title: "Publisher Operators"
path: /documentation/combine/just-publisher-operators
url: https://developer.apple.com/documentation/combine/just-publisher-operators
kind: collectionGroup
module: Combine
---

# Publisher Operators

*API Collection*

Methods that create downstream publishers or subscribers to act on the elements they receive.

## Topics

### Mapping elements

- [`map(_:)`](just/map(__)~d86dda.md)
- [`tryMap(_:)`](just/trymap(__)~008ea3.md)
- [`mapError(_:)`](just/maperror(__)~758f7d.md)
- [`scan(_:_:)`](just/scan(____)~29fb9b.md)
- [`tryScan(_:_:)`](just/tryscan(____)~60e7ec.md)
- [`setFailureType(to:)`](just/setfailuretype(to_)~5ac4f4.md)

### Filtering elements

- [`filter(_:)`](just/filter(__)~1c174b.md)
- [`compactMap(_:)`](just/compactmap(__)~a27cf7.md)
- [`removeDuplicates()`](just/removeduplicates().md)
- [`removeDuplicates(by:)`](just/removeduplicates(by_)~678587.md)
- [`tryRemoveDuplicates(by:)`](just/tryremoveduplicates(by_)~30abc5.md)
- [`replaceEmpty(with:)`](just/replaceempty(with_)~143f47.md)
- [`replaceError(with:)`](just/replaceerror(with_)~d133b3.md)

### Reducing elements

- [`collect()`](just/collect().md)
- [`ignoreOutput()`](just/ignoreoutput().md)
- [`reduce(_:_:)`](just/reduce(____)~6df4b1.md)
- [`tryReduce(_:_:)`](just/tryreduce(____)~f11046.md)

### Applying mathematical operations on elements

- [`count()`](just/count().md)
- [`max()`](just/max().md)
- [`max(by:)`](just/max(by_)~05d9c8.md)
- [`min()`](just/min().md)
- [`min(by:)`](just/min(by_)~c443e0.md)

### Applying matching criteria to elements

- [`contains(_:)`](just/contains(__)~6f3567.md)
- [`contains(where:)`](just/contains(where_)~646c7d.md)
- [`tryContains(where:)`](just/trycontains(where_)~87e183.md)
- [`allSatisfy(_:)`](just/allsatisfy(__)~9bf685.md)
- [`tryAllSatisfy(_:)`](just/tryallsatisfy(__)~24c15c.md)

### Applying sequence operations to elements

- [`dropFirst(_:)`](just/dropfirst(__)~dcd204.md)
- [`drop(while:)`](just/drop(while_)~ca523a.md)
- [`append(_:)`](just/append(__)-7eyqj~7c605d.md)
- [`append(_:)`](just/append(__)-7sxlu~5ffc5a.md)
- [`prepend(_:)`](just/prepend(__)-39e57~20c1d5.md)
- [`prepend(_:)`](just/prepend(__)-7fg73~0c6f37.md)
- [`prefix(_:)`](just/prefix(__)~0c90e3.md)
- [`prefix(while:)`](just/prefix(while_)~c1b423.md)

### Selecting specific elements

- [`first()`](just/first().md)
- [`first(where:)`](just/first(where_)~3ff63b.md)
- [`last()`](just/last().md)
- [`last(where:)`](just/last(where_)~abb9e2.md)
- [`output(at:)`](just/output(at_)~3faadc.md)
- [`output(in:)`](just/output(in_)~4198fc.md)

### Handling errors

- [`retry(_:)`](just/retry(__)~c7b8a1.md)
