// Git: the branches the crew checks out for each step, and the pushes after them.

import { log, sh } from "./base.mjs";
import { branchOf, pairBranches } from "./steps.mjs";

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

// Checks out the piece's branch, making it from main if it doesn't exist yet.
export const checkoutPiece = (piece) => {
    const branch = branchOf(piece);
    git("fetch", "-q", "origin", "main");
    let exists = true;
    try {
        git("fetch", "-q", "origin", branch);
    } catch {
        exists = false;
    }
    git("checkout", "-q", "-B", branch, exists ? `origin/${branch}` : "origin/main");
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
