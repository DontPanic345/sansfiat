// The vendors a step can run on, and the shape each one has: a **Vendor**. Outside relay/vendors/,
// nothing in the crew knows how a vendor's CLI starts, what its stream says, how its usage is read
// or what env it needs.
//
// A Vendor:
//   name                 its name in a step's block (`vendor`)
//   hook                 true when a hook tells the session its windows as it works; false, and
//                        the runner itself stops the session as the 5-hour window passes 85%
//   secrets.env          the env names that are its secrets: kept from every other vendor's
//                        session, and redacted from every transcript
//   secrets.keep         the names in secrets.env its own session keeps (absent: all of them; a
//                        vendor that signs in from a file keeps none)
//   secrets.extra()      further strings to redact, such as the tokens inside a sign-in file
//   models(rung)         the ladder's rung ({model, effort}, in Claude's names) as
//                        { model, effort, board } in its own names; the block keeps it as `ran`.
//                        A rung named in one of its own models runs as that model
//   own                  its models' short names that aren't Claude's (absent: none). A step on
//                        one of them prefers this vendor
//   rung(rung)           one of its own models as the rung in Claude's names (with `own`)
//   install()            installs its CLI (`node relay/relay.mjs install`)
//   version()            its CLI's name and version, for the log and the block's `cli`
//   command(step, ran)   { cmd, args, env }: the prompt goes on stdin; env is added to the
//                        crew's, from which the runner removes the crew's secrets and every
//                        other vendor's
//   reader(step, ran)    fed each stdout line (`line(text)`) and polled every few seconds
//                        (`poll()`, for facts that arrive in a file, such as a rollout);
//                        `usage` is the latest windows while it runs, `refused` a reason the
//                        session can't do the step as soon as it is known; `end({timedOut})`
//                        gives the **record**: { model, refused, said, cost (list $), context
//                        (%), compactions, usage (windows or null), limited }. A reader may
//                        also give `files`: [{ suffix, path }] to keep, redacted, beside the
//                        transcript
//   usage()              the windows now: { session, weekly, weeklyResetsAt, sessionResetsAt }
//   before(), after()    around every session or probe, after() even when it crashed (a
//                        sign-in written before and read back after)
//   signedIn             whether the last attempt could sign in
//
// Windows are percentages; the resets are Dates (sessionResetsAt may be null).

import { claude } from "./claude.mjs";
import { codex } from "./codex.mjs";

export const VENDORS = { claude, codex };

// The vendor a crew without a choice reads usage from.
export const HOME = claude;

// The vendor whose own model `model` is, or null for a model in Claude's names.
export const modelVendor = (model, vendors = VENDORS) => Object.keys(vendors).find((n) => vendors[n].own?.includes(model)) ?? null;

// The vendor a model belongs to: its owner, or Claude for a rung.
export const homeOf = (model, vendors = VENDORS) => modelVendor(model, vendors) ?? "claude";

// What `vendor` runs a step's model and effort as: another vendor's own model goes back to its rung first.
export const ranOn = (vendor, meta, vendors = VENDORS) => {
    const owner = modelVendor(meta.model, vendors);
    return vendor.models(owner && owner !== vendor.name ? vendors[owner].rung(meta) : meta);
};

export const vendorOf = (name) => {
    const v = VENDORS[name];
    if (!v) throw new Error(`no vendor ${name}: the vendors are ${Object.keys(VENDORS).join(", ")}`);
    return v;
};
