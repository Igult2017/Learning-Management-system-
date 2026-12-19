# Build stage
FROM node:20-alpine as builder

WORKDIR /app

COPY package*.json ./
COPY apps/web/package*.json ./apps/web/
COPY crates/ ./crates/

RUN cd apps/web && npm ci

COPY apps/web/ ./apps/web/
COPY crates/ ./crates/

RUN cd apps/web && npm run build

# Runtime stage
FROM node:20-alpine

WORKDIR /app

COPY --from=builder /app/apps/web/public ./public
COPY --from=builder /app/apps/web/.next ./.next
COPY --from=builder /app/apps/web/node_modules ./node_modules
COPY --from=builder /app/apps/web/package.json ./package.json

EXPOSE 3000

CMD ["npm", "start"]