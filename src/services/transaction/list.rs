use super::*;

impl TransactionService {
    /// Get transactions with filters and pagination. `lang_code` picks the
    /// CATEGORY1 display name (latent-scan2 M8).
    pub async fn get_transactions(
        &self,
        user_id: i64,
        start_date: Option<&str>,
        end_date: Option<&str>,
        category1_code: Option<&str>,
        category2_code: Option<&str>,
        category3_code: Option<&str>,
        min_amount: Option<i64>,
        max_amount: Option<i64>,
        keyword: Option<&str>,
        include_scheduled: bool,
        page: i64,
        per_page: i64,
        lang_code: &str,
    ) -> Result<TransactionListResponse, TransactionError> {
        // Clamp pagination input: per_page = 0 would divide by zero below and
        // negative values would produce a negative OFFSET.
        let page = page.max(1);
        let per_page = per_page.clamp(1, consts::MAX_PER_PAGE);

        // Build WHERE clauses (with table alias 't.')
        let mut where_clauses = vec!["t.USER_ID = ?".to_string()];
        let mut params: Vec<String> = vec![user_id.to_string()];

        // Exclude scheduled transactions by default. When the user opts in,
        // every IS_SCHEDULED row is shown, including each occurrence of a
        // recurring rule — the date filter (TRANSACTION_DATE BETWEEN ...)
        // is what scopes the visible window. Group membership of recurring
        // occurrences is preserved through RULE_ID, not through any
        // representative-row trick that would have to be maintained on
        // every confirm/delete.
        if !include_scheduled {
            where_clauses.push("t.IS_SCHEDULED = 0".to_string());
        }

        if let Some(start) = start_date {
            where_clauses.push("t.TRANSACTION_DATE >= ?".to_string());
            params.push(start.to_string());
        }

        if let Some(end) = end_date {
            where_clauses.push("t.TRANSACTION_DATE <= ?".to_string());
            // TRANSACTION_DATE is stored as 'YYYY-MM-DD HH:MM:SS' but the UI's
            // <input type="date"> sends bare 'YYYY-MM-DD', which under string
            // comparison drops every same-day timestamp. Anchor to end-of-day
            // so the boundary day is included.
            let normalized = if end.len() == 10 {
                format!("{} 23:59:59", end)
            } else {
                end.to_string()
            };
            params.push(normalized);
        }

        if let Some(category1) = category1_code {
            if !category1.is_empty() {
                where_clauses.push("t.CATEGORY1_CODE = ?".to_string());
                params.push(category1.to_string());
            }
        }

        push_detail_category_filters(&mut where_clauses, &mut params, category2_code, category3_code);

        if let Some(min) = min_amount {
            where_clauses.push("t.TOTAL_AMOUNT >= ?".to_string());
            params.push(min.to_string());
        }

        if let Some(max) = max_amount {
            where_clauses.push("t.TOTAL_AMOUNT <= ?".to_string());
            params.push(max.to_string());
        }

        push_keyword_filter(&mut where_clauses, &mut params, keyword);

        let where_clause = where_clauses.join(" AND ");

        // Get total count
        let count_query = format!("{}{}", sql_queries::TRANSACTION_COUNT_BASE, where_clause);
        let mut count_statement = sqlx::query(&count_query);
        for param in &params {
            count_statement = count_statement.bind(param);
        }
        let total_count: i64 = count_statement
            .fetch_one(&self.pool)
            .await?
            .get(0);

        // Calculate pagination
        let offset = (page - 1) * per_page;
        let total_pages = (total_count + per_page - 1) / per_page;

        // Get transactions
        let query = format!(
            "{}{}{} LIMIT ? OFFSET ?",
            sql_queries::TRANSACTION_LIST_BASE,
            where_clause,
            sql_queries::TRANSACTION_LIST_ORDER
        );
        
        let mut statement = sqlx::query_as::<_, Transaction>(&query).bind(lang_code);
        for param in &params {
            statement = statement.bind(param);
        }
        statement = statement.bind(per_page).bind(offset);
        
        let transactions = statement.fetch_all(&self.pool).await?;

        Ok(TransactionListResponse {
            transactions,
            total_count,
            page,
            per_page,
            total_pages,
        })
    }
}

/// Filter by CATEGORY2_CODE / CATEGORY3_CODE of any detail of the header.
fn push_detail_category_filters(
    where_clauses: &mut Vec<String>,
    params: &mut Vec<String>,
    category2_code: Option<&str>,
    category3_code: Option<&str>,
) {
    // CATEGORY2_CODE / CATEGORY3_CODE live on TRANSACTIONS_DETAIL, so filter
    // via EXISTS to keep the header row count stable (no DISTINCT needed).
    if let Some(category2) = category2_code {
        if !category2.is_empty() {
            where_clauses.push(
                "EXISTS (SELECT 1 FROM TRANSACTIONS_DETAIL td \
                 WHERE td.USER_ID = t.USER_ID \
                   AND td.TRANSACTION_ID = t.TRANSACTION_ID \
                   AND td.CATEGORY2_CODE = ?)"
                    .to_string(),
            );
            params.push(category2.to_string());
        }
    }

    if let Some(category3) = category3_code {
        if !category3.is_empty() {
            where_clauses.push(
                "EXISTS (SELECT 1 FROM TRANSACTIONS_DETAIL td \
                 WHERE td.USER_ID = t.USER_ID \
                   AND td.TRANSACTION_ID = t.TRANSACTION_ID \
                   AND td.CATEGORY3_CODE = ?)"
                    .to_string(),
            );
            params.push(category3.to_string());
        }
    }
}

/// Filter by a keyword in the header's or a detail's memo.
fn push_keyword_filter(where_clauses: &mut Vec<String>, params: &mut Vec<String>, keyword: Option<&str>) {
    // Keyword: substring match against memo text on the header row and on
    // any detail row of the same header. MEMO_TEXT is user-supplied so we
    // escape LIKE metacharacters and bind the same pattern twice.
    if let Some(kw) = keyword {
        let kw = kw.trim();
        if !kw.is_empty() {
            let pattern = format!("%{}%", escape_like_pattern(kw));
            where_clauses.push(sql_queries::TRANSACTION_KEYWORD_MEMO_FILTER.to_string());
            params.push(pattern.clone());
            params.push(pattern);
        }
    }
}
