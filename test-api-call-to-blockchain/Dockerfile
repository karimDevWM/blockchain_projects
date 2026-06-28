FROM node:20-alpine

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install production dependencies
RUN npm ci --only=production

# Copy application source
COPY server.js ./

# Expose the API port
EXPOSE 3000

# Run the app
CMD ["node", "server.js"]