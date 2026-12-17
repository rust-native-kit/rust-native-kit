import { label } from "./label.mjs";
export function install(root) {
    if (root.dataset.extension) throw new Error("Double registration");
    root.dataset.extension = label;
    return () => { delete root.dataset.extension; };
}
