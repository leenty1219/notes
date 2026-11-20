#!/usr/bin/env bash
# 对 docs/*.md 中每个 ```rust 代码块跑 `rustdoc --edition 2024 --test`，按文件汇总通过/失败。
#
# 用法：
#   bash tools/check_docs.sh                  # 检查全部 docs/*.md
#   bash tools/check_docs.sh ch04 x06         # 只检查文件名含这些片段的
#   VERBOSE=1 bash tools/check_docs.sh        # 失败文件打印 rustdoc 完整输出
#
# 提示：稳定版 rustdoc 对 compile_fail,E0xxx 只检查"确实编译失败"，不核对错误码；
# 错误码由 tools/check_errors.sh 核对（docs/x06-error-museum.md 的代码块都来自 errors/ 下的示例）。
# 全部通过退出码为 0，否则为 1。

set -u
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 2
tmp=$(mktemp -d "${TMPDIR:-/tmp}/docs-check.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

pass_files=0
fail_files=0
sum_ok=0
sum_failed=0
sum_ignored=0
failed_list=""

printf '%-40s %7s %7s %7s  %s\n' FILE PASSED FAILED IGNORED STATUS
printf '%-40s %7s %7s %7s  %s\n' ---------------------------------------- ------- ------- ------- ------

for f in docs/*.md; do
    [ -e "$f" ] || continue
    if [ "$#" -gt 0 ]; then
        hit=0
        for pat in "$@"; do
            case "$f" in *"$pat"*) hit=1 ;; esac
        done
        [ "$hit" -eq 1 ] || continue
    fi
    name=$(basename "$f")
    rustdoc --edition 2024 --test "$f" >"$tmp/out" 2>&1
    rc=$?
    # rustdoc 会把 compile_fail 块和普通块分成两组，各打印一行 test result，需要累加
    ok=$(grep -E '^test result:' "$tmp/out" | sed -E 's/.* ([0-9]+) passed.*/\1/' | awk '{s+=$1} END {print s+0}')
    bad=$(grep -E '^test result:' "$tmp/out" | sed -E 's/.* ([0-9]+) failed.*/\1/' | awk '{s+=$1} END {print s+0}')
    ign=$(grep -E '^test result:' "$tmp/out" | sed -E 's/.* ([0-9]+) ignored.*/\1/' | awk '{s+=$1} END {print s+0}')
    if [ "$rc" -eq 0 ]; then
        status=PASS
        pass_files=$((pass_files + 1))
    else
        status=FAIL
        fail_files=$((fail_files + 1))
        failed_list="$failed_list $name"
        [ "$bad" -eq 0 ] && bad="?"
        if [ -n "${VERBOSE:-}" ]; then
            echo "=== $name 的 rustdoc 输出 ==="
            cat "$tmp/out"
            echo "=== end ==="
        else
            grep -E '^test .* FAILED' "$tmp/out" | sed 's/^/    /'
        fi
    fi
    printf '%-40s %7s %7s %7s  %s\n' "$name" "$ok" "$bad" "$ign" "$status"
    sum_ok=$((sum_ok + ok))
    case "$bad" in '?') ;; *) sum_failed=$((sum_failed + bad)) ;; esac
    sum_ignored=$((sum_ignored + ign))
done

echo
echo "文件：通过 ${pass_files}，失败 ${fail_files}；代码块：通过 ${sum_ok}，失败 ${sum_failed}，ignored ${sum_ignored}"
[ -n "$failed_list" ] && echo "失败的文件：${failed_list}"
[ "$fail_files" -eq 0 ]
