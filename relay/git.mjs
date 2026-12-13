// Git: the branches the crew checks out for each step, and the pushes after them.

import { log, sh } from "./base.mjs";
import { branchOf, pairBranches } from "./steps.mjs";
import { baseOf, baseBranch, specBranch, fromMain } from "./bench.mjs";

export const git = (...args) => sh("git", args);

// The owner may push to a piece's branch while a run is going, so every push rebases first.
const push = (branch) => {
    for (let i = 1; ; i++) {
        try {
            git("pull", "--rebase", "origin", branch);
            git("push", "origin", `HEAD:${branch}`);
            return;
        } catch (e) {
            try {
                git("rebase", "--abort");
            } catch {
                // no rebase in progress
            }
            if (i >= 3) throw e;
        }
    }
};

// A benchmark piece's base branch: its Base commit with main's Relay on top, made once.
const makeBase = (piece, sha) => {
    const base = baseBranch(piece);
    try {
        git("fetch", "-q", "origin", base);
        return `origin/${base}`;
    } catch {
        // not made yet
    }
    git("checkout", "-q", "--detach", sha);
    const ours = fromMain(git("ls-tree", "--name-only", "origin/main", "relay/").split("\n"));
    const gone = fromMain(git("ls-tree", "--name-only", "HEAD", "relay/").split("\n")).filter((p) => !ours.includes(p));
    if (gone.length) git("rm", "-rq", "--", ...gone);
    git("checkout", "origin/main", "--", ...ours);
    git("commit", "-q", "--allow-empty", "-m", `Relay from main, on ${sha.slice(0, 10)}`);
    git("push", "-q", "origin", `HEAD:refs/heads/${base}`);
    git("fetch", "-q", "origin", base);
    return `origin/${base}`;
};

// Checks out the piece's branch, making it from main if it doesn't exist yet, a benchmark
// piece's from its base branch, or from the arm whose spec it builds.
export const checkoutPiece = (piece) => {
    const branch = branchOf(piece);
    git("fetch", "-q", "origin", "main");
    let exists = true;
    try {
        git("fetch", "-q", "origin", branch);
    } catch {
        exists = false;
    }
    const sha = baseOf(piece);
    const spec = specBranch(piece);
    if (!exists && spec) {
        makeBase(piece, sha);
        git("fetch", "-q", "origin", spec);
    }
    const from = exists ? `origin/${branch}` : spec ? `origin/${spec}` : sha ? makeBase(piece, sha) : "origin/main";
    git("checkout", "-q", "-B", branch, from);
    if (!exists) {
        git("push", "-q", "origin", `HEAD:${branch}`);
        // So a session's plain `git push` goes to the piece's branch, never main.
        git("branch", "-q", "-u", `origin/${branch}`);
    }
    return branch;
};

// Checks out the branch a step runs on. The first of a twinned spec's two runs makes both its
// branches from the piece's branch, so both start from the same commit.
export const checkoutStep = (piece, step) => {
    const branch = checkoutPiece(piece);
    const own = step.meta.branch;
    if (!own) return branch;
    for (const b of pairBranches(piece)) {
        try {
            git("fetch", "-q", "origin", b);
        } catch {
            git("push", "-q", "origin", `origin/${branch}:refs/heads/${b}`);
            git("fetch", "-q", "origin", b);
        }
    }
    git("checkout", "-q", "-B", own, `origin/${own}`);
    git("branch", "-q", "-u", `origin/${own}`);
    return own;
};

// Whatever the session left behind: unpushed commits are pushed if they rebase cleanly. What
// is uncommitted is committed under `keep`, the commit's message, so an unfinished step's next
// attempt starts from it; without `keep` it is dropped. Returns whether it kept anything. The
// runner is thrown away at the end of the job.
export const tidyUp = (branch, keep = null) => {
    let kept = false;
    if (git("status", "--porcelain")) {
        if (keep) {
            log("session left uncommitted changes; committing them");
            git("add", "-A");
            git("commit", "-q", "-m", keep);
            kept = true;
        } else {
            log("session left uncommitted changes; dropping them");
            git("reset", "--hard");
            git("clean", "-fdq", "-e", "relay/runs/");
        }
    }
    if (git("rev-list", `origin/${branch}..HEAD`)) {
        try {
            push(branch);
        } catch (e) {
            log(`could not push the session's commits, dropping them: ${e.message}`);
            git("reset", "--hard", `origin/${branch}`);
            kept = false;
        }
    }
    return kept;
};
