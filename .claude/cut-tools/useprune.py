#!/usr/bin/env python3
"""Prune `use crate::ai::<removed>` leaves from use statements. usage: useprune.py FILE..."""
import re, sys

REMOVED = set("""agent agent_conversations_model agent_providers agent_tips ai_document_view ambient_agents
artifacts blocklist byop_compaction byop_readiness conversation_navigation conversation_status_ui
conversation_utils document execution_profiles facts harness_display llms mcp onboarding predict
request_usage_model restored_conversations skills project_rules_persister artifact_download
attachment_utils""".split())
REMOVED_ROOTS = {"ai_assistant"}

tok_re = re.compile(r"\s*(::|\{|\}|,|\*|[A-Za-z_][A-Za-z0-9_]*)")


def tokenize(s):
    pos, out = 0, []
    while pos < len(s):
        m = tok_re.match(s, pos)
        if not m:
            return None
        out.append(m.group(1))
        pos = m.end()
    return out


def parse(toks, i):
    """parse a use tree: returns (node, i). node = ('path', [segs], child|None) """
    segs = []
    while True:
        t = toks[i]
        if t == "{":
            i += 1
            items = []
            while toks[i] != "}":
                n, i = parse(toks, i)
                items.append(n)
                if toks[i] == ",":
                    i += 1
            i += 1
            return ("path", segs, ("group", items)), i
        if t == "*":
            return ("path", segs, ("glob", None)), i + 1
        segs.append(t)
        i += 1
        if i < len(toks) and toks[i] == "as":
            alias = toks[i + 1]
            return ("path", segs, ("as", alias)), i + 2
        if i < len(toks) and toks[i] == "::":
            i += 1
            continue
        return ("path", segs, None), i


def prune(node, prefix):
    """return pruned node or None"""
    _, segs, child = node
    full = prefix + segs
    # check removal
    if len(full) >= 3 and full[0] == "crate" and full[1] == "ai" and full[2] in REMOVED:
        return None
    if len(full) >= 2 and full[0] == "crate" and full[1] in REMOVED_ROOTS:
        return None
    if len(full) >= 1 and full[0] in REMOVED_ROOTS:
        return None
    if child and child[0] == "group":
        items = [prune(n, full) for n in child[1]]
        items = [n for n in items if n]
        if not items:
            return None
        return ("path", segs, ("group", items))
    return node


def emit(node):
    _, segs, child = node
    s = "::".join(segs)
    if child is None:
        return s
    if child[0] == "glob":
        return (s + "::*") if s else "*"
    if child[0] == "as":
        return s + " as " + child[1]
    inner = ", ".join(emit(n) for n in child[1])
    return (s + "::{" + inner + "}") if s else "{" + inner + "}"


use_re = re.compile(r"(?m)^([ \t]*)((?:#\[[^\]]*\]\s*)*)(pub(?:\([a-z]+\))?\s+)?use\s+([^;]*?);[ \t]*\n?", re.S)


def process(text):
    changed = False

    def sub(m):
        nonlocal changed
        indent, attrs, vis, body = m.group(1), m.group(2), m.group(3) or "", m.group(4)
        if "ai" not in body and "ai_assistant" not in body:
            return m.group(0)
        toks = tokenize(body)
        if not toks:
            return m.group(0)
        try:
            node, _ = parse(toks, 0)
        except IndexError:
            return m.group(0)
        new = prune(node, [])
        if new is node or (new is not None and emit(new) == emit(node)):
            return m.group(0)
        changed = True
        if new is None:
            return ""
        return f"{indent}{attrs}{vis}use {emit(new)};\n"

    return use_re.sub(sub, text), changed


for f in sys.argv[1:]:
    t = open(f).read()
    n, c = process(t)
    if c:
        open(f, "w").write(n)
        print("pruned", f)
