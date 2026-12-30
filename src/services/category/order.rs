use super::*;

impl CategoryService {
    
    /// Move a CATEGORY2 up in the display order. PR9 (Fable-5 #27):
    /// one-line wrapper over the shared swap helper. The old
    /// `current_order <= 1` early-return was redundant because the
    /// sibling lookup finds nothing before the first row and the
    /// helper's `if let Some(...)` arm already treats that as a no-op.
    pub async fn move_category2_up(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category2_with_sibling(user_id, category1_code, category2_code, -1)
            .await
    }

    /// Move a CATEGORY2 down in the display order.
    pub async fn move_category2_down(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category2_with_sibling(user_id, category1_code, category2_code, 1)
            .await
    }

    /// Move a CATEGORY3 up in the display order.
    pub async fn move_category3_up(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category3_with_sibling(
            user_id,
            category1_code,
            category2_code,
            category3_code,
            -1,
        )
        .await
    }

    /// Move a CATEGORY3 down in the display order.
    pub async fn move_category3_down(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        self.swap_category3_with_sibling(
            user_id,
            category1_code,
            category2_code,
            category3_code,
            1,
        )
        .await
    }

    // -----------------------------------------------------------------
    // PR9 (Fable-5 #27): shared display-order swap helpers
    //
    // The 4 `move_category{2,3}_{up,down}` publics were structural
    // clones: fetch current order, add ±1, look up the sibling at
    // that target, and if one exists, run two UPDATEs inside a tx.
    // The `<= 1` guard on the `_up` variants was redundant — when
    // current_order is 1 the target is 0 and the sibling lookup
    // returns None, which the `if let Some(...)` arm already
    // treats as a no-op. Two internal helpers below (one per level)
    // consume `delta = ±1`, and the 4 publics each collapse to a
    // one-line wrapper. Since scan2-M5 the sign of `delta` only picks
    // the direction: the sibling is the nearest visible one, whose
    // order number need not be adjacent.

    pub(super) async fn swap_category2_with_sibling(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        delta: i64,
    ) -> Result<(), CategoryError> {
        // A missing row is `not_found`, not a raw RowNotFound database error
        // (latent-audit L19).
        let current_order: i64 = sqlx::query_scalar(sql_queries::CATEGORY2_GET_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(CategoryError::NotFound)?;

        // Swap with the nearest *visible* sibling: hidden ones are listed
        // after the visible ones, so swapping with one moves nothing on
        // screen (scan2-M5). A missing sibling means there is nothing to
        // swap with (no-op). Any other database error must reach the
        // caller instead of being reported as success.
        let sibling_query = if delta < 0 {
            sql_queries::CATEGORY2_GET_PREV_VISIBLE_SIBLING
        } else {
            sql_queries::CATEGORY2_GET_NEXT_VISIBLE_SIBLING
        };
        let sibling: Option<(String, i64)> = sqlx::query_as(sibling_query)
            .bind(user_id)
            .bind(category1_code)
            .bind(current_order)
            .fetch_optional(&self.pool)
            .await?;

        if let Some((sibling_code, target_order)) = sibling {
            let mut tx = self.pool.begin().await?;
            // Move current to target.
            sqlx::query(sql_queries::CATEGORY2_UPDATE_ORDER)
                .bind(target_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .execute(&mut *tx)
                .await?;
            // Move sibling to the old current position.
            sqlx::query(sql_queries::CATEGORY2_UPDATE_ORDER)
                .bind(current_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(&sibling_code)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
        }

        Ok(())
    }

    pub(super) async fn swap_category3_with_sibling(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
        delta: i64,
    ) -> Result<(), CategoryError> {
        // A missing row is `not_found`, not a raw RowNotFound database error
        // (latent-audit L19).
        let current_order: i64 = sqlx::query_scalar(sql_queries::CATEGORY3_GET_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(category3_code)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(CategoryError::NotFound)?;

        // Nearest visible sibling, as for CATEGORY2 (scan2-M5).
        let sibling_query = if delta < 0 {
            sql_queries::CATEGORY3_GET_PREV_VISIBLE_SIBLING
        } else {
            sql_queries::CATEGORY3_GET_NEXT_VISIBLE_SIBLING
        };
        let sibling: Option<(String, i64)> = sqlx::query_as(sibling_query)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(current_order)
            .fetch_optional(&self.pool)
            .await?;

        if let Some((sibling_code, target_order)) = sibling {
            let mut tx = self.pool.begin().await?;
            sqlx::query(sql_queries::CATEGORY3_UPDATE_ORDER)
                .bind(target_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(category3_code)
                .execute(&mut *tx)
                .await?;
            sqlx::query(sql_queries::CATEGORY3_UPDATE_ORDER)
                .bind(current_order)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(&sibling_code)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
        }

        Ok(())
    }
}
