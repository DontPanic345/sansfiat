// The board, "Sans Fiat Work" (best effort: the crew works without it).

import { OWNER, log } from "./base.mjs";
import { graphql } from "./github.mjs";

const BOARD = "Sans Fiat Work";

let board;

const BOARD_TOKEN = process.env.RELAY_BOARD_TOKEN || undefined;

const loadBoard = async () => {
    if (board !== undefined) return board;
    if (!BOARD_TOKEN) {
        log("the board won't be updated this run: RELAY_BOARD_TOKEN isn't set, and the App can't reach a personal account's project");
        return (board = null);
    }
    try {
        const data = await graphql(
            `query($login: String!, $q: String!) { user(login: $login) { projectsV2(first: 5, query: $q) { nodes {
                id title fields(first: 50) { nodes {
                    ... on ProjectV2Field { id name dataType }
                    ... on ProjectV2SingleSelectField { id name dataType options { id name } } } } } } } }`,
            { login: OWNER, q: BOARD },
            BOARD_TOKEN,
        );
        const project = data.user.projectsV2.nodes.find((p) => p.title === BOARD);
        if (!project) throw new Error(`no project called "${BOARD}"`);
        board = { id: project.id, fields: Object.fromEntries(project.fields.nodes.filter((f) => f.name).map((f) => [f.name, f])) };
    } catch (e) {
        log(`the board isn't reachable, so it won't be updated this run: ${e.message}`);
        board = null;
    }
    return board;
};

// Sets fields on an issue's board item, adding the item first. `values` maps a field name to
// an option name, a number or text; "" clears the field. Each field is set on its own, Status
// first, so one that fails doesn't stop the rest.
export const setBoard = async (nodeId, values) => {
    const b = await loadBoard();
    if (!b) return;
    let item;
    try {
        const added = await graphql(
            `mutation($p: ID!, $c: ID!) { addProjectV2ItemById(input: { projectId: $p, contentId: $c }) { item { id } } }`,
            { p: b.id, c: nodeId },
            BOARD_TOKEN,
        );
        item = added.addProjectV2ItemById.item.id;
    } catch (e) {
        return log(`couldn't add an item to the board: ${e.message}`);
    }
    const names = Object.keys(values).sort((x, y) => (y === "Status") - (x === "Status"));
    for (const name of names) {
        const field = b.fields[name];
        const value = values[name];
        if (!field || value == null) continue;
        try {
            if (value === "") {
                await graphql(
                    `mutation($p: ID!, $i: ID!, $f: ID!) { clearProjectV2ItemFieldValue(input: { projectId: $p, itemId: $i, fieldId: $f }) { projectV2Item { id } } }`,
                    { p: b.id, i: item, f: field.id },
                    BOARD_TOKEN,
                );
                continue;
            }
            let v;
            if (field.options) {
                const option = field.options.find((o) => o.name.toLowerCase() === String(value).toLowerCase());
                if (!option) continue;
                v = { singleSelectOptionId: option.id };
            } else if (field.dataType === "NUMBER") {
                v = { number: Number(value) };
            } else if (field.dataType === "TEXT") {
                v = { text: String(value) };
            } else continue;
            await graphql(
                `mutation($p: ID!, $i: ID!, $f: ID!, $v: ProjectV2FieldValue!) {
                    updateProjectV2ItemFieldValue(input: { projectId: $p, itemId: $i, fieldId: $f, value: $v }) { projectV2Item { id } } }`,
                { p: b.id, i: item, f: field.id, v },
                BOARD_TOKEN,
            );
        } catch (e) {
            log(`couldn't set ${name} on the board: ${e.message}`);
        }
    }
};

export const setStatus = (piece, status, waiting = "") => setBoard(piece.nodeId, { Status: status, "Waiting on": waiting });
