import http from "k6/http";
import { check, fail, sleep } from "k6";
import { Rate, Trend } from "k6/metrics";

const BASE_URL = (__ENV.BASE_URL || "http://localhost:8081").replace(/\/$/, "");
const PROJECT_ID = __ENV.PROJECT_ID;
const EMAIL = __ENV.EMAIL;
const PASSWORD = __ENV.PASSWORD;
const STATUS = __ENV.STATUS || "";
const PRIORITY = __ENV.PRIORITY || "";

if (!PROJECT_ID) {
    fail("PROJECT_ID env var is required");
}

const listDuration = new Trend("issues_list_duration", true);
const listFailed = new Rate("issues_list_failed");

export const options = {
    scenarios: __ENV.VUS
        ? {
              steady: {
                  executor: "constant-vus",
                  vus: Number(__ENV.VUS),
                  duration: __ENV.DURATION || "2m",
              },
          }
        : {
              // Default: ramp up, hold, ramp down.
              ramp: {
                  executor: "ramping-vus",
                  startVUs: 0,
                  stages: [
                      { duration: "30s", target: 25 },
                      { duration: "2m", target: 50 },
                      { duration: "2m", target: 150 },
                      { duration: "2m", target: 50 },
                      { duration: "30s", target: 25 },
                  ],
                  gracefulRampDown: "10s",
              },
          },
    thresholds: {
        http_req_failed: ["rate<0.01"],
        http_req_duration: ["p(95)<500", "p(99)<1000"],
        issues_list_duration: ["p(95)<500"],
        issues_list_failed: ["rate<0.01"],
        checks: ["rate>0.99"],
    },
    summaryTrendStats: ["avg", "min", "med", "max", "p(90)", "p(95)", "p(99)"],
};

// Runs once before the VUs start. Logs in once and shares the token,
// so the test measures the issues endpoint rather than the login endpoint.
export function setup() {
    if (__ENV.TOKEN) {
        return { token: __ENV.TOKEN };
    }
    if (!EMAIL || !PASSWORD) {
        fail("Provide either TOKEN, or EMAIL and PASSWORD, in the environment");
    }

    const res = http.post(
        `${BASE_URL}/api/auth/login`,
        JSON.stringify({ email: EMAIL, password: PASSWORD }),
        {
            headers: { "Content-Type": "application/json" },
            tags: { name: "login" },
        },
    );

    const ok = check(res, { "login returned 200": (r) => r.status === 200 });
    if (!ok) {
        fail(`login failed with status ${res.status}`);
    }
    return { token: res.json("token") };
}

export default function (data) {
    // k6 does not provide URLSearchParams, so build the query string manually.
    const query = [];
    if (STATUS) query.push(`status=${encodeURIComponent(STATUS)}`);
    if (PRIORITY) query.push(`priority=${encodeURIComponent(PRIORITY)}`);
    const qs = query.join("&");
    const url = `${BASE_URL}/api/projects/${PROJECT_ID}/issues${qs ? `?${qs}` : ""}`;

    const res = http.get(url, {
        headers: {
            Accept: "application/json",
            Authorization: `Bearer ${data.token}`,
        },
        tags: { name: "GET /api/projects/:id/issues" },
    });

    listDuration.add(res.timings.duration);

    const ok = check(res, {
        "status is 200": (r) => r.status === 200,
        "body is a JSON array": (r) => {
            try {
                return Array.isArray(r.json());
            } catch (_) {
                return false;
            }
        },
    });
    listFailed.add(!ok);

    // Small think time so the test models a user browsing the board rather than a tight loop.
    sleep(Math.random() * 1 + 0.5);
}

export function handleSummary(data) {
    const out =
        __ENV.SUMMARY_FILE || "perf/k6/results/issues-list-summary.json";
    return {
        stdout: textSummary(data),
        [out]: JSON.stringify(data, null, 2),
    };
}

// Minimal text summary so stdout is readable without an extra dependency.
function textSummary(data) {
    const d = data.metrics.http_req_duration;
    const f = data.metrics.http_req_failed;
    const reqs = data.metrics.http_reqs;
    const lines = [
        "",
        `requests:        ${reqs ? reqs.values.count : 0}`,
        `failed rate:     ${f ? (f.values.rate * 100).toFixed(2) : "n/a"}%`,
        `latency avg:     ${d ? d.values.avg.toFixed(1) : "n/a"} ms`,
        `latency p95:     ${d ? d.values["p(95)"].toFixed(1) : "n/a"} ms`,
        `latency p99:     ${d ? d.values["p(99)"].toFixed(1) : "n/a"} ms`,
        "",
    ];
    return lines.join("\n");
}
