#!/usr/bin/env bash
# 编译错误博物馆自检：errors/*.rs 必须"按预期失败"，errors/fixed/*.rs 必须"干净通过"。
#
# 用法（在仓库根目录或任意目录）：
#   bash tools/check_errors.sh            # 检查全部，打印表格
#   bash tools/check_errors.sh e0382      # 只检查文件名含 e0382 的
#   VERBOSE=1 bash tools/check_errors.sh  # 失败时打印编译器原始输出
#
# 每个 errors/*.rs 第一行是 `// expect: <期望>`，期望有四种写法：
#   E0382            必须编译失败，且所有 error 的错误码都是 E0382
#   msg:<子串>       必须编译失败（没有错误码的错误，如 deny 级 lint），所有 error 行都含该子串
#   warn:<lint>      必须编译成功，并且 rustc 报出名为 <lint> 的 warning
#   clippy:<lint>    必须编译成功，并且 clippy-driver 报出 clippy::<lint>
# 对应的 errors/fixed/<同名>.rs 必须零 error、零 warning（clippy 类用 clippy-driver 检查）。
#
# 全部通过退出码为 0，否则为 1。仅依赖 bash 3.2+、rustc、clippy-driver、grep、sed。

set -u
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 2
filter=${1:-}
tmp=$(mktemp -d "${TMPDIR:-/tmp}/errors-check.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
total=0

# compile <tool> <file> -> 输出写入 $tmp/out，返回编译器退出码
compile() {
    local tool=$1 file=$2
    if [ "$tool" = clippy ]; then
        clippy-driver --edition 2024 --crate-type lib --out-dir "$tmp" "$file" >"$tmp/out" 2>&1
    else
        rustc --edition 2024 --crate-type lib --out-dir "$tmp" "$file" >"$tmp/out" 2>&1
    fi
}

# 列出真正的 error 行（排除末尾汇总行）
error_lines() {
    grep -E '^error' "$tmp/out" | grep -v -E '^error: aborting due to'
}

printf '%-44s %-30s %-8s %-8s %s\n' FILE EXPECT BROKEN FIXED STATUS
printf '%-44s %-30s %-8s %-8s %s\n' -------------------------------------------- ------------------------------ -------- -------- ------

for f in errors/*.rs; do
    [ -e "$f" ] || continue
    name=$(basename "$f" .rs)
    case "$name" in *"$filter"*) ;; *) continue ;; esac
    total=$((total + 1))
    exp=$(head -n 1 "$f" | sed -n 's#^// expect: *##p')
    fixed="errors/fixed/$name.rs"
    broken_res=FAIL
    fixed_res=FAIL
    note=""

    if [ -z "$exp" ]; then
        note="第一行缺少 '// expect: ...'"
    else
        case "$exp" in
        E[0-9][0-9][0-9][0-9])
            if compile rustc "$f"; then
                note="本应编译失败，却通过了"
            else
                bad=$(error_lines | grep -v -F "error[$exp]" | head -n 1)
                n=$(error_lines | grep -c -F "error[$exp]")
                if [ -n "$bad" ]; then
                    note="出现了别的错误: $bad"
                elif [ "$n" -eq 0 ]; then
                    note="没有看到 $exp"
                else
                    broken_res=ok
                fi
            fi
            ;;
        msg:*)
            want=${exp#msg:}
            if compile rustc "$f"; then
                note="本应编译失败，却通过了"
            else
                bad=$(error_lines | grep -v -F "$want" | head -n 1)
                n=$(error_lines | wc -l | tr -d ' ')
                if [ -n "$bad" ]; then
                    note="出现了别的错误: $bad"
                elif [ "$n" -eq 0 ]; then
                    note="没有 error 输出"
                else
                    broken_res=ok
                fi
            fi
            ;;
        warn:*)
            lint=${exp#warn:}
            if compile rustc "$f"; then
                if grep -q -E "(warn|deny)\($lint\)" "$tmp/out"; then
                    broken_res=ok
                else
                    note="没有看到 warning: $lint"
                fi
            else
                note="本应只有 warning，却编译失败"
            fi
            ;;
        clippy:*)
            lint=${exp#clippy:}
            if compile clippy "$f"; then
                if grep -q -E "(warn|deny)\(clippy::$lint\)" "$tmp/out"; then
                    broken_res=ok
                else
                    note="clippy 没有报 $lint"
                fi
            else
                note="本应只有 warning，却编译失败"
            fi
            ;;
        *)
            note="无法识别的 expect: $exp"
            ;;
        esac
    fi
    [ "$broken_res" = ok ] || { [ -n "${VERBOSE:-}" ] && { echo "--- $f"; cat "$tmp/out"; }; }

    # 修复版
    tool=rustc
    case "$exp" in clippy:*) tool=clippy ;; esac
    if [ ! -e "$fixed" ]; then
        note="${note:+$note; }缺少 $fixed"
    elif compile "$tool" "$fixed"; then
        if grep -q -E '^warning' "$tmp/out"; then
            note="${note:+$note; }修复版有 warning"
            [ -n "${VERBOSE:-}" ] && { echo "--- $fixed"; cat "$tmp/out"; }
        else
            fixed_res=ok
        fi
    else
        note="${note:+$note; }修复版仍然编译失败"
        [ -n "${VERBOSE:-}" ] && { echo "--- $fixed"; cat "$tmp/out"; }
    fi

    if [ "$broken_res" = ok ] && [ "$fixed_res" = ok ]; then
        pass=$((pass + 1))
        status=PASS
    else
        fail=$((fail + 1))
        status="FAIL  $note"
    fi
    printf '%-44s %-30s %-8s %-8s %s\n' "$name" "${exp:-?}" "$broken_res" "$fixed_res" "$status"
done

# fixed/ 里不应有孤儿文件
for g in errors/fixed/*.rs; do
    [ -e "$g" ] || continue
    name=$(basename "$g" .rs)
    case "$name" in *"$filter"*) ;; *) continue ;; esac
    if [ ! -e "errors/$name.rs" ]; then
        fail=$((fail + 1))
        printf '%-44s %-30s %-8s %-8s %s\n' "$name" - - - "FAIL  fixed/ 里有孤儿文件"
    fi
done

echo
echo "共 ${total} 个示例：通过 ${pass}，失败 ${fail}"
[ "$fail" -eq 0 ]
