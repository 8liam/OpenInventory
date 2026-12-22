/** The scenario this server process was started with. */
import { loadGateway, loadScenario } from "../fixture.ts";
import { PARITY_ENV } from "../parity.config.ts";

const name = process.env[PARITY_ENV.scenario];
if (!name) throw new Error(`${PARITY_ENV.scenario} is not set`);

export const scenario = await loadScenario(name);
export const gatewayFile = await loadGateway();
