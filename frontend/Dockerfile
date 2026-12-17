# syntax=docker/dockerfile:1

# 1) Build the SPA
FROM node:lts-alpine AS builder
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . ./
RUN npm run build

# 2) Serve the static build with nginx, proxying /api to the backend service.
#    The official nginx image runs envsubst on /etc/nginx/templates/*.template at start.
FROM nginxinc/nginx-unprivileged:stable-alpine AS runtime
COPY --from=builder /app/dist /usr/share/nginx/html
COPY nginx/default.conf.template /etc/nginx/templates/default.conf.template

# PORT is set by Render; BACKEND_URL must point at the backend service, e.g. https://expense-tracker-api.onrender.com
ENV PORT=8080
EXPOSE 8080
